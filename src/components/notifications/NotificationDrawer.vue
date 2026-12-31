<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useNotificationStore } from "../../stores/notificationStore";
import { useAuthStore } from "../../stores/authStore";
import { useLanguageStore } from "../../stores/languageStore";
import {
  Bell,
  X,
  Check,
  CheckCheck,
  Volume2,
  VolumeX,
  CheckCircle2,
  Loader2,
  Megaphone,
  Star,
} from "lucide-vue-next";

defineProps<{
  isOpen: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "openNetworkModal"): void;
}>();

const isDesktopTauri =
  typeof window !== "undefined" &&
  ("__TAURI_INTERNALS__" in window || "__TAURI__" in window);

const cleanNotifText = (text?: string | null): string =>
  (text || "")
    .replace(/[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}]/gu, "")
    .replace(/\s+/g, " ")
    .trim();

const notifStore = useNotificationStore();
const authStore = useAuthStore();
const languageStore = useLanguageStore();
const activeFilter = ref<"all" | "unread" | "alert">("all");
const isActivatingPush = ref(false);
const pushActivatedSuccess = ref(false);

const handleActivatePush = async () => {
  isActivatingPush.value = true;
  try {
    const granted = await notifStore.requestNativePermission();
    if (granted) {
      pushActivatedSuccess.value = true;
      setTimeout(() => {
        pushActivatedSuccess.value = false;
      }, 4000);
    }
  } finally {
    isActivatingPush.value = false;
  }
};

onMounted(() => {
  notifStore.loadNotifications();
});

const filteredNotifications = computed(() => {
  if (activeFilter.value === "unread") {
    return notifStore.notifications.filter((n) => !n.est_lu);
  }
  if (activeFilter.value === "alert") {
    return notifStore.notifications.filter(
      (n) => n.type === "critical" || n.type === "warning",
    );
  }
  return notifStore.notifications;
});

const formatDate = (iso: string) => {
  try {
    const d = new Date(iso);
    return `${d.toLocaleDateString("fr-FR")} à ${d.toLocaleTimeString("fr-FR", { hour: "2-digit", minute: "2-digit" })}`;
  } catch {
    return iso;
  }
};
</script>

<template>
  <div
    v-if="isOpen"
    class="fixed inset-x-0 bottom-0 z-[70] flex items-center justify-end bg-black/40 backdrop-blur-xs select-none"
    :class="isDesktopTauri ? 'top-9' : 'top-0'"
    @click.self="emit('close')"
  >
    <aside
      class="bg-card border-l border-border h-full w-full max-w-md flex flex-col text-foreground"
    >
      <!-- En-tête compact -->
      <header
        class="px-4 py-3 border-b border-border bg-card flex items-center justify-between shrink-0"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <div
            class="w-8 h-8 rounded-[4px] border border-border bg-muted/40 text-brand flex items-center justify-center shrink-0"
          >
            <Bell class="w-4 h-4" />
          </div>
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <h3 class="font-semibold text-foreground text-sm truncate">
                Centre de Notifications
              </h3>
              <span
                v-if="notifStore.unreadCount > 0"
                class="text-[10px] px-1.5 py-0.5 rounded-[3px] bg-rose-600 text-white font-semibold tabular-nums"
              >
                {{ notifStore.unreadCount }}
              </span>
            </div>
            <p class="text-[11px] text-muted-foreground truncate">
              Flux d'événements et alertes temps réel
            </p>
          </div>
        </div>

        <div class="flex items-center gap-1 shrink-0">
          <button
            type="button"
            @click="notifStore.toggleSound"
            class="p-1.5 rounded-[4px] hover:bg-muted text-muted-foreground hover:text-foreground transition cursor-pointer"
            :title="
              notifStore.isSoundEnabled
                ? 'Couper le son des alertes'
                : 'Activer le carillon sonore'
            "
          >
            <Volume2
              v-if="notifStore.isSoundEnabled"
              class="w-4 h-4 text-brand"
            />
            <VolumeX v-else class="w-4 h-4 text-muted-foreground" />
          </button>

          <button
            type="button"
            @click="emit('close')"
            class="p-1.5 rounded-[4px] text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
            aria-label="Fermer"
          >
            <X class="w-4 h-4" />
          </button>
        </div>
      </header>

      <!-- Accès direct Annonces & Avis Réseau (masqué pour candidat/moniteur) -->
      <div
        v-if="
          authStore.currentRole !== 'eleve' &&
          authStore.currentRole !== 'moniteur'
        "
        class="px-4 py-2 bg-muted/20 border-b border-border flex items-center justify-between text-xs shrink-0"
      >
        <button
          type="button"
          @click="emit('openNetworkModal')"
          class="flex items-center gap-1.5 text-brand font-semibold text-[11px] hover:underline cursor-pointer"
        >
          <Megaphone class="w-3.5 h-3.5" />
          <span>Annonces réseau &amp; Noter le système</span>
        </button>
        <span
          class="inline-flex items-center gap-1 text-[10px] font-medium px-1.5 py-0.5 rounded-[3px] border border-border bg-card text-muted-foreground"
        >
          <Star class="w-2.5 h-2.5 text-amber-500 fill-amber-500" />
          <span>Avis</span>
        </span>
      </div>

      <!-- Bannière d'autorisation push OS -->
      <div
        v-if="!notifStore.isPermissionGranted"
        class="px-4 py-2.5 bg-muted/40 border-b border-border text-xs flex items-center justify-between gap-2 shrink-0"
      >
        <span class="text-[11px] text-foreground leading-tight">
          Activez les notifications bureau pour recevoir les alertes même app fermée.
        </span>
        <button
          type="button"
          :disabled="isActivatingPush"
          @click="handleActivatePush"
          class="shrink-0 h-7 px-2.5 rounded-[4px] bg-brand text-white font-semibold text-[10.5px] hover:bg-brand-dark transition cursor-pointer flex items-center gap-1.5 disabled:opacity-50"
        >
          <Loader2 v-if="isActivatingPush" class="w-3 h-3 animate-spin" />
          <span>{{ isActivatingPush ? "Activation..." : "Activer" }}</span>
        </button>
      </div>

      <!-- Confirmation activation push -->
      <div
        v-else-if="pushActivatedSuccess"
        class="px-4 py-2 bg-emerald-500/10 border-b border-emerald-500/30 text-xs flex items-center gap-2 text-emerald-700 dark:text-emerald-300 shrink-0"
      >
        <CheckCircle2 class="w-3.5 h-3.5 shrink-0 text-emerald-600" />
        <span class="text-[11px] font-medium">
          Notifications bureau activées avec succès.
        </span>
      </div>

      <!-- Onglets filtres & Tout lire -->
      <div
        class="px-4 py-2 border-b border-border bg-card flex items-center justify-between gap-2 shrink-0 text-xs"
      >
        <div class="inline-flex items-center gap-0.5 rounded-[4px] border border-border bg-muted/40 p-0.5">
          <button
            type="button"
            @click="activeFilter = 'all'"
            class="px-2 py-0.5 rounded-[3px] text-[11px] font-medium transition cursor-pointer"
            :class="
              activeFilter === 'all'
                ? 'bg-card text-foreground border border-border font-semibold'
                : 'text-muted-foreground hover:text-foreground border border-transparent'
            "
          >
            Toutes ({{ notifStore.notifications.length }})
          </button>
          <button
            type="button"
            @click="activeFilter = 'unread'"
            class="px-2 py-0.5 rounded-[3px] text-[11px] font-medium transition cursor-pointer"
            :class="
              activeFilter === 'unread'
                ? 'bg-card text-foreground border border-border font-semibold'
                : 'text-muted-foreground hover:text-foreground border border-transparent'
            "
          >
            Non lues ({{ notifStore.unreadCount }})
          </button>
          <button
            type="button"
            @click="activeFilter = 'alert'"
            class="px-2 py-0.5 rounded-[3px] text-[11px] font-medium transition cursor-pointer"
            :class="
              activeFilter === 'alert'
                ? 'bg-card text-foreground border border-border font-semibold'
                : 'text-muted-foreground hover:text-foreground border border-transparent'
            "
          >
            Urgences
          </button>
        </div>

        <button
          v-if="notifStore.unreadCount > 0"
          type="button"
          @click="notifStore.markAllAsRead"
          class="text-[11px] font-medium text-brand hover:underline flex items-center gap-1 cursor-pointer shrink-0"
        >
          <CheckCheck class="w-3.5 h-3.5" />
          <span>Tout lire</span>
        </button>
      </div>

      <!-- Liste compacte et épurée -->
      <div class="flex-1 overflow-y-auto divide-y divide-border text-xs">
        <div
          v-if="notifStore.isLoading && notifStore.notifications.length === 0"
          class="py-16 text-center text-muted-foreground flex flex-col items-center justify-center gap-2"
        >
          <Loader2 class="w-5 h-5 animate-spin text-brand" />
          <span>Chargement des notifications...</span>
        </div>

        <div
          v-else-if="filteredNotifications.length === 0"
          class="py-16 text-center text-muted-foreground space-y-1.5"
        >
          <CheckCircle2 class="w-8 h-8 text-emerald-500 mx-auto opacity-75" />
          <div class="font-semibold text-foreground">Aucune notification</div>
          <p class="text-[11px]">Vous êtes à jour.</p>
        </div>

        <div
          v-for="n in filteredNotifications"
          :key="n.id"
          @click="notifStore.markAsRead(n.id)"
          class="px-4 py-3 transition cursor-pointer space-y-1.5 group"
          :class="
            n.est_lu
              ? 'bg-card text-muted-foreground hover:bg-muted/30'
              : 'bg-brand/[0.03] hover:bg-muted/40'
          "
        >
          <div class="flex items-start justify-between gap-2">
            <div class="flex items-center gap-2 min-w-0">
              <span
                class="w-1.5 h-1.5 rounded-full shrink-0"
                :class="
                  n.type === 'critical'
                    ? 'bg-rose-500'
                    : n.type === 'warning'
                      ? 'bg-amber-500'
                      : n.type === 'success'
                        ? 'bg-emerald-500'
                        : 'bg-brand'
                "
              />
              <span class="text-xs font-semibold text-foreground truncate">
                {{ languageStore.translateDynamic(cleanNotifText(n.titre)) }}
              </span>
            </div>

            <span class="shrink-0 font-mono text-[10px] text-muted-foreground">
              {{ formatDate(n.created_at) }}
            </span>
          </div>

          <p class="text-[11.5px] text-muted-foreground leading-snug pl-3.5">
            {{ languageStore.translateDynamic(cleanNotifText(n.message)) }}
          </p>

          <div class="flex items-center justify-between pl-3.5 pt-0.5">
            <span
              class="text-[9.5px] uppercase font-mono font-medium px-1.5 py-0.2 rounded-[3px] bg-muted text-muted-foreground border border-border"
            >
              {{ n.module }}
            </span>

            <button
              v-if="!n.est_lu"
              type="button"
              @click.stop="notifStore.markAsRead(n.id)"
              class="opacity-0 group-hover:opacity-100 text-[10.5px] font-medium text-brand hover:underline flex items-center gap-0.5 transition cursor-pointer"
              title="Marquer comme lu"
            >
              <Check class="w-3 h-3" />
              <span>Marquer lu</span>
            </button>
          </div>
        </div>
      </div>

      <!-- Pied de tiroir -->
      <footer
        class="px-4 py-2.5 border-t border-border bg-muted/20 flex items-center justify-between text-[11px] text-muted-foreground shrink-0"
      >
        <div class="flex items-center gap-1.5">
          <span class="w-1.5 h-1.5 rounded-full bg-emerald-500"></span>
          <span>Connecté</span>
        </div>
        <button
          type="button"
          @click="emit('close')"
          class="font-semibold text-foreground hover:underline cursor-pointer"
        >
          Fermer
        </button>
      </footer>
    </aside>
  </div>
</template>
