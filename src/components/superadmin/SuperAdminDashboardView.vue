<script setup lang="ts">
import { ref, onMounted, onUnmounted } from "vue";
import { useAuthStore } from "../../stores/authStore";
import { useLanguageStore } from "../../stores/languageStore";
import { superAdminApi } from "../../services/superAdminService";
import { useGuichetStore } from "../../stores/guichetStore";
import { toUserFriendlyMessage } from "../../services/errorTelemetryService";
import { nativeNotificationEngine } from "../../services/nativeNotificationService";
import { authBackend } from "../../services/authBackendService";
import {
  technicalErrorsLog,
  clearTechnicalErrors,
} from "../../services/errorTelemetryService";
import { AlertTriangle, Trash2 } from "lucide-vue-next";
import type { SuperAdminStats, SchoolItemSummary } from "../../types";

// Composants factorisés
import SuperAdminHeader from "./SuperAdminHeader.vue";
import SuperAdminSidebar, { type SuperAdminTab } from "./SuperAdminSidebar.vue";
import SuperAdminSchoolsView from "./views/SuperAdminSchoolsView.vue";
import SuperAdminLicencesView from "./views/SuperAdminLicencesView.vue";
import SuperAdminPermissionsView from "./views/SuperAdminPermissionsView.vue";
import SuperAdminAuditView from "./views/SuperAdminAuditView.vue";
import SuperAdminTelemetryView from "./views/SuperAdminTelemetryView.vue";
import SuperAdminAlertsView from "./views/SuperAdminAlertsView.vue";
import SuperAdminAnnouncementsView from "./views/SuperAdminAnnouncementsView.vue";
import SuperAdminFeedbacksView from "./views/SuperAdminFeedbacksView.vue";
import SuperAdminSupportTicketsView from "./views/SuperAdminSupportTicketsView.vue";
import SuspendSchoolConfirmModal from "./modals/SuspendSchoolConfirmModal.vue";

const authStore = useAuthStore();
const guichetStore = useGuichetStore();
const languageStore = useLanguageStore();

// État de navigation
const activeTab = ref<SuperAdminTab>("schools");
const searchQuery = ref("");
const isLoading = ref(true);
const suspendTargetSchool = ref<SchoolItemSummary | null>(null);
const isSuspendModalOpen = ref(false);
const isTogglingStatus = ref(false);
let unsubscribeWs: (() => void) | null = null;

const auditViewRef = ref<InstanceType<typeof SuperAdminAuditView> | null>(null);
const ticketsViewRef = ref<InstanceType<typeof SuperAdminSupportTicketsView> | null>(null);

// Statistiques d'infrastructure
const stats = ref<SuperAdminStats>({
  total_schools: 0,
  active_schools: 0,
  total_users: 0,
  total_candidats: 0,
  total_volume_paiement: 0,
  cloud_status: "ONLINE",
  cluster_latency_ms: 24,
});

// Données des auto-écoles
const schools = ref<SchoolItemSummary[]>([]);

const loadData = async () => {
  isLoading.value = true;
  try {
    const data = await superAdminApi.getDashboardData(searchQuery.value);
    stats.value = data.stats;
    schools.value = data.schools || [];
  } catch (err: any) {
    console.error("Erreur chargement super-admin:", err);
  } finally {
    isLoading.value = false;
  }
};

const refreshCurrentView = async () => {
  await loadData();
  if (activeTab.value === "audit" && auditViewRef.value) {
    auditViewRef.value.reload();
  }
  if (activeTab.value === "tickets" && ticketsViewRef.value) {
    ticketsViewRef.value.reload();
  }
};

const handleToggleStatus = (school: SchoolItemSummary) => {
  suspendTargetSchool.value = school;
  isSuspendModalOpen.value = true;
};

const confirmToggleStatus = async () => {
  const school = suspendTargetSchool.value;
  if (!school) return;
  const newStatus = !school.est_actif;
  isTogglingStatus.value = true;
  try {
    await superAdminApi.toggleSchoolStatus(school.id, newStatus);
    school.est_actif = newStatus;
    school.statut_licence = newStatus ? "ACTIVE" : "SUSPENDUE";
    isSuspendModalOpen.value = false;
    suspendTargetSchool.value = null;
    guichetStore.showToast(
      newStatus
        ? `${school.nom_commercial} — ${languageStore.t("Établissement réactivé en temps réel.")}`
        : `${school.nom_commercial} — ${languageStore.t("Établissement suspendu en temps réel.")}`,
      newStatus ? "success" : "info",
    );
  } catch (err: any) {
    guichetStore.showToast(
      toUserFriendlyMessage(
        err?.message || languageStore.t("Impossible de modifier le statut."),
        "super-admin:status",
      ),
      "error",
    );
  } finally {
    isTogglingStatus.value = false;
  }
};

const handleLogout = () => {
  authStore.logoutWeb();
  authStore.webPortalView = "super_admin_login";
  if (
    typeof window !== "undefined" &&
    window.location.pathname.startsWith("/super-admin")
  ) {
    window.history.pushState({}, "", "/super-admin/login");
  }
};

onMounted(() => {
  const session = authBackend.getActiveSession();
  if (session?.token) {
    nativeNotificationEngine.connect(session.token);
  }
  loadData();

  // Écoute temps réel des événements Super-Admin (ex: nouvelle auto-école inscrite, modification licence, statut ou ticket support)
  unsubscribeWs = nativeNotificationEngine.subscribe((event) => {
    if (
      event.type === "SCHOOL_REGISTERED" ||
      event.type === "SUPER_ADMIN_REFRESH"
    ) {
      loadData();
    }
    if (
      event.type === "NOTIFICATION_NEW" &&
      event.data?.module === "super_admin" &&
      activeTab.value === "tickets" &&
      ticketsViewRef.value
    ) {
      ticketsViewRef.value.reload();
    }
  });
});

onUnmounted(() => {
  if (unsubscribeWs) {
    unsubscribeWs();
    unsubscribeWs = null;
  }
});
</script>

<template>
  <div
    class="flex-1 w-full flex flex-col bg-background text-foreground font-sans select-none antialiased overflow-hidden"
  >
    <!-- 1. En-tête Principal Topbar Unique (Recherche, Télémétrie, Actions) -->
    <SuperAdminHeader
      :search-query="searchQuery"
      :is-loading="isLoading"
      :latency-ms="stats.cluster_latency_ms"
      :active-tab="activeTab"
      @update:search-query="searchQuery = $event"
      @refresh="refreshCurrentView"
      @logout="handleLogout"
    />

    <!-- 2. Corps Principal : Sidebar Unique + Connexion dynamique des Vues -->
    <div class="flex-1 flex overflow-hidden">
      <!-- Composant Unique : Sidebar Latérale de Navigation -->
      <SuperAdminSidebar
        :active-tab="activeTab"
        :stats="stats"
        @select-tab="activeTab = $event"
      />

      <!-- Contenu Principal des Vues Système -->
      <main class="flex-1 flex flex-col overflow-hidden bg-card px-4 pb-2 pt-2">
        <div
          class="flex-1 border border-border rounded-[4px] overflow-y-auto bg-background p-4 sm:p-5 space-y-4"
        >
          <!-- Alerte discrète vers Logs & Télémétrie si erreurs techniques détectées -->
          <div
            v-if="technicalErrorsLog.length > 0 && activeTab !== 'telemetry'"
            class="rounded-[4px] border border-amber-500/30 bg-amber-500/5 px-3 py-2 text-xs flex items-center justify-between gap-2"
          >
            <div class="flex items-center gap-2 text-amber-700 dark:text-amber-300 min-w-0">
              <AlertTriangle class="h-3.5 w-3.5 shrink-0" />
              <span class="font-medium truncate">
                {{ technicalErrorsLog.length }} {{ $t("erreur(s) technique(s) interceptée(s)") }} ·
                <span class="font-mono text-[11px]">{{ technicalErrorsLog[0]?.technicalMessage }}</span>
              </span>
            </div>
            <div class="flex items-center gap-2 shrink-0">
              <button
                type="button"
                @click="activeTab = 'telemetry'"
                class="rounded-[3px] border border-border bg-card px-2 py-0.5 text-[11px] font-semibold text-foreground hover:bg-muted transition cursor-pointer"
              >
                {{ $t("Ouvrir Logs & Télémétrie") }}
              </button>
              <button
                type="button"
                @click="clearTechnicalErrors"
                class="rounded-[3px] border border-border bg-card p-1 text-muted-foreground hover:text-foreground transition cursor-pointer"
                :title="$t('Effacer')"
              >
                <Trash2 class="h-3 w-3" />
              </button>
            </div>
          </div>

          <!-- Onglet 1 : Auto-Écoles & Flotte (Édition, Suspension, Suppression) -->
          <SuperAdminSchoolsView
            v-if="activeTab === 'schools'"
            :schools="schools"
            :is-loading="isLoading"
            @toggle-status="handleToggleStatus"
            @reload="loadData"
          />

          <!-- Onglet 2 : Quotas Machines & Licences (Jours, Mois, Années, Machines) -->
          <SuperAdminLicencesView
            v-else-if="activeTab === 'licences'"
            :schools="schools"
            :is-loading="isLoading"
            @reload="loadData"
          />

          <!-- Onglet 3 : Matrice des Droits d'Accès & Modules Dédiés -->
          <SuperAdminPermissionsView
            v-else-if="activeTab === 'permissions'"
            :schools="schools"
            :is-loading="isLoading"
            @reload="loadData"
          />

          <!-- Onglet 4 : Journal d'Audit & Sécurité Système -->
          <SuperAdminAuditView
            v-else-if="activeTab === 'audit'"
            ref="auditViewRef"
          />

          <!-- Onglet 7 : Logs & Télémétrie APM -->
          <SuperAdminTelemetryView
            v-else-if="activeTab === 'telemetry'"
            :stats="stats"
            @open-audit="activeTab = 'audit'"
          />

          <!-- Onglet 7 : Diffusion d'Alertes Réseau -->
          <SuperAdminAlertsView
            v-else-if="activeTab === 'alerts'"
            :schools="schools"
            :search-query="searchQuery"
          />

          <!-- Onglet 8 : Annonces & Événements Réseau -->
          <SuperAdminAnnouncementsView
            v-else-if="activeTab === 'announcements'"
            :schools="schools"
            :search-query="searchQuery"
          />

          <!-- Onglet 9 : Avis & Satisfaction des Auto-Écoles -->
          <SuperAdminFeedbacksView
            v-else-if="activeTab === 'feedbacks'"
            :schools="schools"
            :search-query="searchQuery"
          />

          <!-- Onglet 10 : Tickets Support & Interventions -->
          <SuperAdminSupportTicketsView
            v-else-if="activeTab === 'tickets'"
            ref="ticketsViewRef"
            :search-query="searchQuery"
          />
        </div>
      </main>
    </div>

    <SuspendSchoolConfirmModal
      :is-open="isSuspendModalOpen"
      :school="suspendTargetSchool"
      :is-loading="isTogglingStatus"
      @close="isSuspendModalOpen = false"
      @confirm="confirmToggleStatus"
    />
  </div>
</template>
