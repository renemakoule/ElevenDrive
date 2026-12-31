// ==============================================================================
// ElevenDrive - Configuration centralisée des URLs depuis les variables .env
// ==============================================================================

const rawApiUrl = (
  (import.meta.env?.VITE_API_URL as string | undefined) || ""
).trim();

const rawApiDevUrl = (
  (import.meta.env?.VITE_API_DEV_URL as string | undefined) || ""
).trim();

const isDevMode = Boolean(import.meta.env?.DEV);

function isTauriWebviewOrigin(origin: string): boolean {
  return (
    origin.includes("tauri.localhost") || origin.startsWith("tauri://")
  );
}

/**
 * Résout l'origine du serveur Go (ex: https://api.mondomaine.com).
 * Utilise VITE_API_URL en priorité ; supporte une URL personnalisée en local ; n'utilise localhost qu'en mode dev.
 */
export function resolveBackendOrigin(): string {
  // 1. Surcharge manuelle explicite (permet de basculer Local <-> Cloud depuis l'UI)
  if (typeof localStorage !== "undefined") {
    const customUrl = localStorage.getItem("elevendrive_custom_api_url");
    if (customUrl) {
      try {
        const parsed = new URL(customUrl);
        return `${parsed.protocol}//${parsed.host}`;
      } catch {}
    }
  }

  // 2. Tunnel HTTPS dev (ngrok / cloudflared) : passer par le proxy Vite /api du même domaine
  if (
    isDevMode &&
    typeof window !== "undefined" &&
    /\.(ngrok-free\.app|ngrok-free\.dev|ngrok\.io|trycloudflare\.com|loca\.lt)$/i.test(
      window.location.hostname,
    )
  ) {
    return window.location.origin;
  }

  // 3. En mode développement local (`npm run dev` / `npm run tauri dev`), cibler le backend Go local (.env VITE_API_DEV_URL)
  // (sauf si VITE_FORCE_PROD_API=true est explicitement défini dans .env)
  const forceProdInDev =
    String(import.meta.env?.VITE_FORCE_PROD_API || "").toLowerCase() === "true";
  if (isDevMode && !forceProdInDev) {
    if (rawApiDevUrl) {
      try {
        const parsed = new URL(rawApiDevUrl);
        return `${parsed.protocol}//${parsed.host}`;
      } catch {
        return rawApiDevUrl.replace(/\/api(\/auth)?\/?$/i, "").replace(/\/+$/, "");
      }
    }
    return "http://localhost:8080";
  }

  // 3. Variable d'environnement injectée au build de production (VITE_API_URL)
  if (rawApiUrl) {
    try {
      const parsed = new URL(rawApiUrl);
      return `${parsed.protocol}//${parsed.host}`;
    } catch {
      return rawApiUrl.replace(/\/api(\/auth)?\/?$/i, "").replace(/\/+$/, "");
    }
  }

  if (
    typeof window !== "undefined" &&
    window.location?.origin &&
    !isTauriWebviewOrigin(window.location.origin)
  ) {
    return window.location.origin;
  }

  // 3. Serveur de test / staging temporaire par défaut
  return "https://elevendrive.onrender.com";
}

export const BACKEND_ORIGIN = resolveBackendOrigin();
export const API_BASE_URL = BACKEND_ORIGIN ? `${BACKEND_ORIGIN}/api` : "/api";
export const AUTH_API_BASE_URL = BACKEND_ORIGIN
  ? `${BACKEND_ORIGIN}/api/auth`
  : "/api/auth";

/** URL WebSocket vers /api/ws dérivée de VITE_API_URL (ws:// ou wss://). */
export function getWsApiBaseUrl(): string {
  const origin =
    BACKEND_ORIGIN ||
    (typeof window !== "undefined" ? window.location.origin : "");
  if (!origin) return "";
  const wsOrigin = origin
    .replace(/^http:\/\//i, "ws://")
    .replace(/^https:\/\//i, "wss://");
  return `${wsOrigin}/api/ws`;
}

/** URL publique du portail Web / QR Code (dev local ou production). */
export function getPublicAppOrigin(mode?: "dev" | "prod"): string {
  const envPublic = (
    (import.meta.env?.VITE_PUBLIC_APP_URL as string | undefined) || ""
  )
    .trim()
    .replace(/\/+$/, "");
  const envPublicDev = (
    (import.meta.env?.VITE_PUBLIC_APP_DEV_URL as string | undefined) || ""
  )
    .trim()
    .replace(/\/+$/, "");
  const cleanEnvPublic =
    envPublic && !envPublic.includes("votre-domaine.com") ? envPublic : "";

  if (mode === "dev") {
    if (envPublicDev) return envPublicDev;
    if (
      typeof window !== "undefined" &&
      window.location?.origin &&
      !isTauriWebviewOrigin(window.location.origin) &&
      window.location.origin.includes("localhost")
    ) {
      return window.location.origin;
    }
    return "http://localhost:1420";
  }

  if (mode === "prod") {
    return cleanEnvPublic || "https://eleven-drive.vercel.app";
  }

  if (isDevMode) {
    if (envPublicDev) return envPublicDev;
    if (
      typeof window !== "undefined" &&
      window.location?.origin &&
      !isTauriWebviewOrigin(window.location.origin)
    ) {
      return window.location.origin;
    }
    return "http://localhost:1420";
  }

  if (cleanEnvPublic) return cleanEnvPublic;

  if (
    typeof window !== "undefined" &&
    window.location?.origin &&
    !isTauriWebviewOrigin(window.location.origin)
  ) {
    return window.location.origin;
  }
  return "https://eleven-drive.vercel.app";
}

export const R2_PUBLIC_URL = (
  (import.meta.env?.VITE_R2_PUBLIC_URL as string | undefined) || ""
)
  .trim()
  .replace(/\/+$/, "");

export const JITSI_BASE_URL =
  (
    (import.meta.env?.VITE_JITSI_BASE_URL as string | undefined) || ""
  )
    .trim()
    .replace(/\/+$/, "") || "https://meet.jit.si";

