<script setup lang="ts">
import { ref, computed } from "vue";
import type { SuperAdminStats } from "../../../types";
import {
  apmSummary,
  technicalErrorsLog,
  clearTechnicalErrors,
  resetApmMetrics,
} from "../../../services/errorTelemetryService";
import {
  AlertTriangle,
  Database,
  Zap,
  Trash2,
  Search,
  History,
  RotateCcw,
} from "lucide-vue-next";

const props = defineProps<{
  stats: SuperAdminStats;
}>();

const emit = defineEmits<{
  (e: "open-audit"): void;
}>();

const filterText = ref("");

const displayedLatencyMs = computed(() =>
  apmSummary.value.avgLatencyMs > 0
    ? apmSummary.value.avgLatencyMs
    : props.stats.cluster_latency_ms || 0,
);

const filteredErrors = computed(() => {
  const q = filterText.value.trim().toLowerCase();
  if (!q) return technicalErrorsLog.value;
  return technicalErrorsLog.value.filter(
    (item) =>
      item.code.toLowerCase().includes(q) ||
      item.context.toLowerCase().includes(q) ||
      item.technicalMessage.toLowerCase().includes(q),
  );
});

const isCloudHealthy = computed(
  () =>
    props.stats.cloud_status !== "OFFLINE" &&
    apmSummary.value.errorsPerMinute < 5,
);
</script>

<template>
  <div class="space-y-4">
    <!-- En-tête Logs & Télémétrie APM -->
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <div class="flex items-center gap-2.5 flex-wrap">
          <h2 class="text-sm sm:text-base font-bold text-foreground">
            {{ $t("Logs & Télémétrie APM") }}
          </h2>
          <span
            class="inline-flex items-center gap-1.5 rounded-full border px-2 py-0.5 text-[10px] font-semibold"
            :class="
              isCloudHealthy
                ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400'
                : 'border-amber-500/30 bg-amber-500/10 text-amber-600 dark:text-amber-400'
            "
          >
            <span
              class="h-1.5 w-1.5 rounded-full"
              :class="isCloudHealthy ? 'bg-emerald-500' : 'bg-amber-500'"
            />
            {{ isCloudHealthy ? $t("Surveillance Active") : $t("Dégradé") }}
          </span>
        </div>
        <p class="text-[11px] sm:text-xs text-muted-foreground mt-0.5">
          {{ $t("Métriques temps réel, détection de latence (>800ms) et statut de connexion PostgreSQL Neon.") }}
        </p>
      </div>

      <div class="flex items-center gap-2">
        <button
          type="button"
          @click="emit('open-audit')"
          class="inline-flex items-center gap-1.5 rounded-[4px] border border-border bg-card px-2.5 py-1.5 text-xs font-medium text-foreground hover:bg-muted transition cursor-pointer"
        >
          <History class="h-3.5 w-3.5 text-brand" />
          <span>{{ $t("Journal d'Audit") }}</span>
        </button>

        <button
          type="button"
          @click="resetApmMetrics"
          class="inline-flex items-center gap-1.5 rounded-[4px] border border-border bg-card px-2.5 py-1.5 text-xs font-medium text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
          :title="$t('Réinitialiser les compteurs APM')"
        >
          <RotateCcw class="h-3.5 w-3.5" />
          <span class="hidden sm:inline">{{ $t("Réinitialiser") }}</span>
        </button>
      </div>
    </div>

    <!-- 4 Cartes KPIs APM -->
    <div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
      <div class="rounded-[4px] border border-border bg-card p-3.5 space-y-2">
        <div class="flex items-center justify-between text-[11px] text-muted-foreground">
          <span>{{ $t("Débit d'Erreurs") }}</span>
          <span
            class="h-2 w-2 rounded-full"
            :class="apmSummary.errorsPerMinute === 0 ? 'bg-emerald-500' : 'bg-rose-500'"
          />
        </div>
        <div class="flex items-baseline gap-1.5">
          <span class="text-xl font-bold tabular-nums text-foreground">
            {{ apmSummary.errorsPerMinute }}
          </span>
          <span class="text-[11px] text-muted-foreground font-mono">
            err / min ({{ apmSummary.errorRatePct.toFixed(2) }}%)
          </span>
        </div>
      </div>

      <div class="rounded-[4px] border border-border bg-card p-3.5 space-y-2">
        <div class="flex items-center justify-between text-[11px] text-muted-foreground">
          <span>{{ $t("Temps de Réponse") }}</span>
          <span class="text-[10px] font-medium">{{ $t("Moyenne") }}</span>
        </div>
        <div class="flex items-baseline gap-1.5">
          <span class="text-xl font-bold tabular-nums text-foreground">
            {{ displayedLatencyMs }}
          </span>
          <span class="text-[11px] text-muted-foreground font-mono">ms</span>
        </div>
      </div>

      <div class="rounded-[4px] border border-border bg-card p-3.5 space-y-2">
        <div class="flex items-center justify-between text-[11px] text-muted-foreground">
          <span>{{ $t("Appels Lents (>800ms)") }}</span>
          <Zap class="h-3.5 w-3.5 text-amber-500" />
        </div>
        <div class="flex items-baseline gap-1.5">
          <span class="text-xl font-bold tabular-nums text-foreground">
            {{ apmSummary.slowCallsCount }}
          </span>
          <span class="text-[11px] text-muted-foreground font-mono">
            {{ $t("interceptés") }}
          </span>
        </div>
      </div>

      <div class="rounded-[4px] border border-border bg-card p-3.5 space-y-2">
        <div class="flex items-center justify-between text-[11px] text-muted-foreground">
          <span>{{ $t("Pool DB & Timeouts") }}</span>
          <Database class="h-3.5 w-3.5 text-brand" />
        </div>
        <div class="flex items-baseline gap-1.5">
          <span class="text-xl font-bold tabular-nums text-foreground">
            {{ apmSummary.timeoutCount }}
          </span>
          <span class="text-[11px] text-muted-foreground font-mono">
            timeouts ({{ apmSummary.slowCallsCount }} {{ $t("lents") }})
          </span>
        </div>
      </div>
    </div>

    <!-- Barre Gestionnaire de Connexion Neon -->
    <div
      class="rounded-[4px] border border-border bg-card px-3.5 py-2.5 flex flex-wrap items-center justify-between gap-2 text-xs"
    >
      <div class="flex items-center gap-2 min-w-0">
        <span
          class="h-2 w-2 rounded-full shrink-0"
          :class="stats.cloud_status !== 'OFFLINE' ? 'bg-emerald-500' : 'bg-rose-500'"
        />
        <span class="font-semibold text-foreground">
          {{ $t("Gestionnaire de Connexion PostgreSQL Neon :") }}
        </span>
        <span class="text-muted-foreground font-mono text-[11px] truncate">
          {{ $t("Statut") }} = {{ stats.cloud_status || "ONLINE" }} | {{ $t("Latence Cluster") }} =
          {{ stats.cluster_latency_ms || 0 }}ms | {{ $t("Écoles actives") }} =
          {{ stats.active_schools }}/{{ stats.total_schools }}
        </span>
      </div>
      <span
        class="rounded-[3px] border border-border bg-muted/50 px-2 py-0.5 font-mono text-[10px] text-muted-foreground"
      >
        Backend Go + Neon PostgreSQL
      </span>
    </div>

    <!-- 2 Panneaux détaillés côte à côte -->
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-3">
      <!-- Débit d'Erreurs -->
      <div class="rounded-[4px] border border-border bg-card p-3.5 space-y-3">
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-1.5 text-xs font-semibold text-foreground">
            <AlertTriangle class="h-3.5 w-3.5 text-rose-500" />
            <span>{{ $t("Débit d'Erreurs") }}</span>
          </div>
          <span
            class="rounded-[3px] border px-2 py-0.5 text-[10px] font-semibold"
            :class="
              apmSummary.errorsPerMinute === 0
                ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400'
                : 'border-rose-500/30 bg-rose-500/10 text-rose-600 dark:text-rose-400'
            "
          >
            {{ apmSummary.errorsPerMinute === 0 ? $t("Nominal") : $t("Alerte") }}
          </span>
        </div>

        <div class="grid grid-cols-2 gap-2.5">
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Débit instantané") }}</div>
            <div class="mt-1 text-sm font-bold tabular-nums text-foreground">
              {{ apmSummary.errorsPerMinute }}
              <span class="text-[10.5px] font-normal text-muted-foreground">err / min</span>
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Taux d'erreurs") }}</div>
            <div class="mt-1 text-sm font-bold tabular-nums text-foreground">
              {{ apmSummary.errorRatePct.toFixed(2) }}%
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Erreurs cumulées") }}</div>
            <div class="mt-1 text-sm font-bold tabular-nums text-foreground">
              {{ apmSummary.totalErrors }}
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Requêtes mesurées") }}</div>
            <div class="mt-1 text-sm font-bold tabular-nums text-foreground">
              {{ apmSummary.totalRequests }}
            </div>
          </div>
        </div>
      </div>

      <!-- Pool DB & Timeouts -->
      <div class="rounded-[4px] border border-border bg-card p-3.5 space-y-3">
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-1.5 text-xs font-semibold text-foreground">
            <Database class="h-3.5 w-3.5 text-brand" />
            <span>{{ $t("Pool DB & Timeouts") }}</span>
          </div>
          <span
            class="rounded-[3px] border px-2 py-0.5 text-[10px] font-semibold"
            :class="
              apmSummary.timeoutCount === 0
                ? 'border-emerald-500/30 bg-emerald-500/10 text-emerald-600 dark:text-emerald-400'
                : 'border-amber-500/30 bg-amber-500/10 text-amber-600 dark:text-amber-400'
            "
          >
            {{ apmSummary.timeoutCount === 0 ? $t("Pool Sain") : $t("Surveillance") }}
          </span>
        </div>

        <div class="grid grid-cols-2 gap-2.5">
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Timeouts réseau / DB") }}</div>
            <div class="mt-1 text-sm font-bold tabular-nums text-foreground">
              {{ apmSummary.timeoutCount }}
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Requêtes lentes (>800ms)") }}</div>
            <div
              class="mt-1 text-sm font-bold tabular-nums"
              :class="apmSummary.slowCallsCount > 0 ? 'text-amber-500' : 'text-foreground'"
            >
              {{ apmSummary.slowCallsCount }}
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Échantillons récents") }}</div>
            <div class="mt-1 text-sm font-bold tabular-nums text-foreground">
              {{ apmSummary.samples.length }}
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-background/60 p-2.5">
            <div class="text-[10.5px] text-muted-foreground">{{ $t("Latence Cluster") }}</div>
            <div class="mt-1 text-sm font-bold tabular-nums text-foreground">
              {{ stats.cluster_latency_ms || 0 }}
              <span class="text-[10.5px] font-normal text-muted-foreground">ms</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Logs Techniques & Traces d'Erreurs -->
    <div class="rounded-[4px] border border-border bg-card overflow-hidden">
      <div
        class="px-3.5 py-2.5 border-b border-border flex flex-wrap items-center justify-between gap-2"
      >
        <div class="flex items-center gap-2 text-xs font-semibold text-foreground">
          <AlertTriangle class="h-3.5 w-3.5 text-rose-500" />
          <span>{{ $t("Logs Techniques & Traces d'Erreurs") }}</span>
          <span class="font-mono text-[10px] text-muted-foreground">
            ({{ filteredErrors.length }})
          </span>
        </div>

        <div class="flex items-center gap-2 w-full sm:w-auto">
          <div class="relative flex-1 sm:w-64">
            <Search
              class="pointer-events-none absolute left-2.5 top-1/2 h-3 w-3 -translate-y-1/2 text-muted-foreground"
            />
            <input
              v-model="filterText"
              type="text"
              :placeholder="$t('Filtrer erreurs, codes ED-ERR-...')"
              class="h-7 w-full rounded-[3px] border border-border bg-background pl-7 pr-2.5 text-[11px] text-foreground placeholder:text-muted-foreground focus:border-brand focus:outline-none"
            />
          </div>

          <button
            v-if="technicalErrorsLog.length > 0"
            type="button"
            @click="clearTechnicalErrors"
            class="inline-flex h-7 items-center gap-1 rounded-[3px] border border-border bg-background px-2 text-[11px] text-muted-foreground hover:text-foreground transition cursor-pointer shrink-0"
          >
            <Trash2 class="h-3 w-3" />
            <span>{{ $t("Effacer") }}</span>
          </button>
        </div>
      </div>

      <div
        v-if="filteredErrors.length === 0"
        class="px-4 py-6 text-center text-xs text-muted-foreground"
      >
        {{ $t("Aucune erreur technique enregistrée pour le moment.") }}
      </div>

      <div v-else class="max-h-72 overflow-y-auto divide-y divide-border">
        <div
          v-for="err in filteredErrors"
          :key="err.id"
          class="px-3.5 py-2.5 flex flex-col sm:flex-row sm:items-center justify-between gap-2 text-xs hover:bg-muted/30 transition"
        >
          <div class="flex items-start sm:items-center gap-2 min-w-0 flex-wrap">
            <span
              class="shrink-0 rounded-[3px] border border-rose-500/30 bg-rose-500/10 px-1.5 py-0.5 font-mono text-[10px] font-bold text-rose-600 dark:text-rose-400"
            >
              SYSTEM ERROR
            </span>
            <span
              class="shrink-0 rounded-[3px] border border-border bg-muted px-1.5 py-0.5 font-mono text-[10px] font-semibold text-foreground"
            >
              {{ err.code }}
            </span>
            <span class="shrink-0 font-mono text-[11px] text-brand font-medium">
              {{ err.context }}
            </span>
            <span class="font-mono text-[11px] text-muted-foreground break-all">
              {{ err.technicalMessage }}
            </span>
          </div>
          <span class="shrink-0 font-mono text-[10px] text-muted-foreground">
            {{ new Date(err.timestamp).toLocaleString("fr-FR") }}
          </span>
        </div>
      </div>
    </div>
  </div>
</template>
