import { computed, ref } from "vue";

export interface TechnicalErrorEntry {
  id: string;
  code: string;
  timestamp: string;
  context: string;
  technicalMessage: string;
  userMessage: string;
}

export interface ApiMetricSample {
  endpoint: string;
  durationMs: number;
  ok: boolean;
  status: number;
  timestamp: number;
}

interface StoredApmMetrics {
  totalRequests: number;
  totalErrors: number;
  slowCallsCount: number;
  timeoutCount: number;
  samples: ApiMetricSample[];
}

const STORAGE_KEY = "elevendrive_tech_errors_v1";
const APM_STORAGE_KEY = "elevendrive_apm_metrics_v1";
const MAX_ERRORS = 50;
const MAX_SAMPLES = 60;
const SLOW_THRESHOLD_MS = 800;

function loadStoredErrors(): TechnicalErrorEntry[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw);
    return Array.isArray(parsed) ? parsed : [];
  } catch {
    return [];
  }
}

function loadStoredApm(): StoredApmMetrics {
  try {
    const raw = localStorage.getItem(APM_STORAGE_KEY);
    if (!raw) {
      return {
        totalRequests: 0,
        totalErrors: 0,
        slowCallsCount: 0,
        timeoutCount: 0,
        samples: [],
      };
    }
    const parsed = JSON.parse(raw);
    return {
      totalRequests: Number(parsed.totalRequests) || 0,
      totalErrors: Number(parsed.totalErrors) || 0,
      slowCallsCount: Number(parsed.slowCallsCount) || 0,
      timeoutCount: Number(parsed.timeoutCount) || 0,
      samples: Array.isArray(parsed.samples) ? parsed.samples : [],
    };
  } catch {
    return {
      totalRequests: 0,
      totalErrors: 0,
      slowCallsCount: 0,
      timeoutCount: 0,
      samples: [],
    };
  }
}

export const technicalErrorsLog = ref<TechnicalErrorEntry[]>(
  typeof localStorage !== "undefined" ? loadStoredErrors() : [],
);

export const apmMetricsState = ref<StoredApmMetrics>(
  typeof localStorage !== "undefined"
    ? loadStoredApm()
    : {
        totalRequests: 0,
        totalErrors: 0,
        slowCallsCount: 0,
        timeoutCount: 0,
        samples: [],
      },
);

function persistErrors(list: TechnicalErrorEntry[]) {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(list));
  } catch {
    // ignore storage quota errors
  }
}

function persistApm(state: StoredApmMetrics) {
  try {
    localStorage.setItem(APM_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // ignore storage quota errors
  }
}

const TECHNICAL_PATTERNS = [
  /https?:\/\//i,
  /backend\s*go/i,
  /\bapi\b/i,
  /postgresql|postgres|neon|sqlite|sqlstate|dial tcp|no such host|econnrefused/i,
  /failed to fetch|networkerror|typeerror|unexpected token|json/i,
  /erreur api\s*\(\d+\)/i,
  /serveur d'authentification|serveur cloud|serveur api|serveur non joignable/i,
  /vérifiez que le backend/i,
];

export function isTechnicalErrorMessage(msg: string): boolean {
  return TECHNICAL_PATTERNS.some((re) => re.test(msg));
}

function deriveErrorCode(context: string, msg: string): string {
  if (/postgresql|postgres|neon|sqlite|sql|dial tcp/i.test(msg)) {
    return "ED-ERR-DB";
  }
  if (/fetch|network|econnrefused|no such host|injoignable|502|503|504/i.test(msg)) {
    return "ED-ERR-NET";
  }
  if (/auth|login|register|token|401|403/i.test(context + " " + msg)) {
    return "ED-ERR-AUTH";
  }
  return "ED-ERR-RUNTIME";
}

/**
 * Enregistre une erreur technique dans le journal réservé au Super-Admin.
 */
export function recordTechnicalError(
  context: string,
  technicalMessage: string,
  userMessage = "",
): void {
  const cleanTech = (technicalMessage || "").trim();
  if (!cleanTech) return;

  const entry: TechnicalErrorEntry = {
    id: `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`,
    code: deriveErrorCode(context, cleanTech),
    timestamp: new Date().toISOString(),
    context,
    technicalMessage: cleanTech,
    userMessage,
  };

  const next = [entry, ...technicalErrorsLog.value].slice(0, MAX_ERRORS);
  technicalErrorsLog.value = next;
  persistErrors(next);
}

/**
 * Enregistre une métrique réelle d'appel API (latence, statut, appels lents > 800ms).
 */
export function recordApiCallMetric(
  endpoint: string,
  durationMs: number,
  ok: boolean,
  status = 0,
): void {
  const rounded = Math.max(1, Math.round(durationMs));
  const isSlow = rounded > SLOW_THRESHOLD_MS;
  const isTimeout = !ok && (status === 0 || status === 408 || status === 504);

  const cur = apmMetricsState.value;
  const next: StoredApmMetrics = {
    totalRequests: cur.totalRequests + 1,
    totalErrors: cur.totalErrors + (ok ? 0 : 1),
    slowCallsCount: cur.slowCallsCount + (isSlow ? 1 : 0),
    timeoutCount: cur.timeoutCount + (isTimeout ? 1 : 0),
    samples: [
      {
        endpoint,
        durationMs: rounded,
        ok,
        status,
        timestamp: Date.now(),
      },
      ...cur.samples,
    ].slice(0, MAX_SAMPLES),
  };

  apmMetricsState.value = next;
  persistApm(next);
}

export const apmSummary = computed(() => {
  const s = apmMetricsState.value;
  const avgLatencyMs =
    s.samples.length > 0
      ? Math.round(
          s.samples.reduce((acc, item) => acc + item.durationMs, 0) /
            s.samples.length,
        )
      : 0;
  const errorRatePct =
    s.totalRequests > 0
      ? Number(((s.totalErrors / s.totalRequests) * 100).toFixed(2))
      : 0;
  const oneMinuteAgo = Date.now() - 60_000;
  const errorsPerMinute = s.samples.filter(
    (item) => !item.ok && item.timestamp >= oneMinuteAgo,
  ).length;

  return {
    ...s,
    avgLatencyMs,
    errorRatePct,
    errorsPerMinute,
  };
});

export function clearTechnicalErrors(): void {
  technicalErrorsLog.value = [];
  persistErrors([]);
}

export function resetApmMetrics(): void {
  const empty: StoredApmMetrics = {
    totalRequests: 0,
    totalErrors: 0,
    slowCallsCount: 0,
    timeoutCount: 0,
    samples: [],
  };
  apmMetricsState.value = empty;
  persistApm(empty);
}

/**
 * Transforme tout message d'erreur technique en message clair pour l'utilisateur final,
 * tout en conservant le détail technique dans le journal Super-Admin.
 */
export function toUserFriendlyMessage(
  rawMessage: string,
  context = "application",
): string {
  const msg = (rawMessage || "").trim();
  if (!msg) {
    return "Une erreur est survenue. Veuillez réessayer.";
  }

  if (!isTechnicalErrorMessage(msg)) {
    return msg;
  }

  let friendly =
    "Une erreur est survenue lors du traitement. Veuillez réessayer dans un instant.";

  if (
    /contacter le serveur|serveur non joignable|failed to fetch|networkerror|econnrefused|dial tcp|no such host|injoignable|502|503|504/i.test(
      msg,
    )
  ) {
    friendly =
      "Impossible de joindre le service pour le moment. Vérifiez votre connexion Internet et réessayez.";
  } else if (/postgresql|postgres|neon|sqlite|sql|500/i.test(msg)) {
    friendly =
      "Le service est momentanément indisponible. Veuillez réessayer dans quelques instants.";
  }

  recordTechnicalError(context, msg, friendly);
  return friendly;
}
