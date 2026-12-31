<script setup lang="ts">
import { ref, computed } from "vue";
import { useGuichetStore } from "../../../stores/guichetStore";
import { useAuthStore } from "../../../stores/authStore";
import { useLanguageStore } from "../../../stores/languageStore";
import CandidateProgressSection from "./CandidateProgressSection.vue";
import CandidatePaymentsHistory from "./CandidatePaymentsHistory.vue";
import CandidateCredentialsSection from "./CandidateCredentialsSection.vue";
import {
  X,
  User,
  Phone,
  CreditCard,
  CalendarDays,
  HeartPulse,
  FileText,
  Archive,
  Loader2,
} from "lucide-vue-next";

defineProps<{
  isOpen: boolean;
  isLoading?: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
}>();

const store = useGuichetStore();
const authStore = useAuthStore();
const languageStore = useLanguageStore();

const isContractModalOpen = ref(false);

const detail = computed(() => store.activeDossierDetail);

const encaisse = computed(() =>
  detail.value
    ? detail.value.dossier.montant_total - detail.value.dossier.solde_restant
    : 0,
);

const pctPaye = computed(() => {
  const total = detail.value?.dossier.montant_total ?? 0;
  return total > 0
    ? Math.min(100, Math.round((encaisse.value / total) * 100))
    : 0;
});

const clamp = (n: number | undefined) =>
  Math.max(0, Math.min(100, Math.round(n ?? 0)));

const pctCode = computed(() => clamp(detail.value?.progression_code_pct));
const pctConduite = computed(() =>
  clamp(detail.value?.progression_conduite_pct),
);

const derogationActive = computed(() =>
  detail.value
    ? Boolean(detail.value.dossier.derogation_conduite_accordee) ||
      store.derogationsAccorde.includes(detail.value.dossier.id)
    : false,
);

// La conduite n'est verrouillée que si le solde n'est pas réglé ET que moins de 60 % a été payé
const conduiteVerrouillee = computed(() => {
  if (!detail.value) return false;
  const soldeRestant = detail.value.dossier.solde_restant ?? 0;
  if (soldeRestant <= 0) return false;
  return pctPaye.value < 60;
});

const visiteMedicaleLabel = (statut?: string) => {
  const map: Record<string, string> = {
    VALIDE_SANS_RESERVE: "Valide sans réserve",
    VALIDE_AVEC_VERRES: "Valide avec verres",
    EN_ATTENTE: "En attente",
    INAPTE: "Inapte",
  };
  return map[statut || ""] || statut || "—";
};

const infos = computed(() => {
  const c = detail.value?.candidat;
  if (!c) return [];
  return [
    { icon: Phone, label: "WhatsApp", value: c.telephone_whatsapp || "—" },
    {
      icon: CreditCard,
      label: c.type_piece_id || "Pièce",
      value: c.numero_piece_id || "—",
    },
    {
      icon: CalendarDays,
      label: "Né(e) le",
      value: c.date_naissance || "—",
    },
    {
      icon: HeartPulse,
      label: "Visite médicale",
      value: languageStore.t(visiteMedicaleLabel(c.visite_medicale_statut)),
    },
  ];
});

const fcfa = (n: number) => (n ?? 0).toLocaleString("fr-FR");

const statutLabel = (s: string) => {
  const t = (s ?? "").replace(/_/g, " ").toLowerCase();
  return t.charAt(0).toUpperCase() + t.slice(1);
};

const goToArchivage = () => {
  emit("close");
  authStore.setActiveSection("archivage");
};
</script>

<template>
  <Teleport to="body">
    <div
      v-if="isOpen"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-3 sm:p-4"
      @click.self="emit('close')"
    >
      <div
        class="flex max-h-[90vh] w-full max-w-3xl flex-col overflow-hidden rounded-[6px] border border-border bg-card shadow-lg"
      >
        <!-- En-tête -->
        <div
          class="flex items-center justify-between gap-3 border-b border-border px-4 py-3 sm:px-5 shrink-0"
        >
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <h2 class="truncate text-sm font-semibold text-foreground">
                {{
                  detail
                    ? `${detail.candidat.nom} ${detail.candidat.prenoms}`
                    : $t("Dossier candidat")
                }}
              </h2>
              <span
                v-if="detail"
                class="hidden sm:inline-flex items-center rounded-[3px] border border-border bg-muted/60 px-1.5 py-0.5 text-[10px] font-medium text-foreground shrink-0"
              >
                {{ $t(statutLabel(detail.dossier.statut_dossier)) }}
              </span>
            </div>
            <p
              v-if="detail"
              class="mt-0.5 flex flex-wrap items-center gap-x-2 text-[11px] text-muted-foreground"
            >
              <span class="font-mono font-medium text-brand-dark">
                N° {{ detail.dossier.numero_dossier }}
              </span>
              <span>·</span>
              <span>{{ $td(detail.formule.intitule) }}</span>
              <span>·</span>
              <span>
                {{
                  detail.dossier.mode_formation_theorique === "EN_LIGNE"
                    ? $t("En Ligne")
                    : detail.dossier.mode_formation_theorique === "HYBRIDE"
                      ? $t("Hybride")
                      : $t("En Salle")
                }}
              </span>
            </p>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <button
              v-if="detail"
              type="button"
              @click="isContractModalOpen = true"
              class="inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border bg-card px-2.5 text-xs font-medium text-foreground hover:bg-muted transition cursor-pointer"
            >
              <FileText class="h-3.5 w-3.5 text-muted-foreground" />
              <span class="hidden sm:inline">{{ $t("Contrat A4") }}</span>
            </button>

            <button
              v-if="detail"
              type="button"
              @click="goToArchivage"
              class="inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border bg-card px-2.5 text-xs font-medium text-brand hover:bg-brand/10 transition cursor-pointer"
            >
              <Archive class="h-3.5 w-3.5" />
              <span class="hidden sm:inline">{{ $t("Archivage") }}</span>
            </button>

            <button
              type="button"
              @click="emit('close')"
              class="inline-flex h-8 w-8 items-center justify-center rounded-[4px] border border-border bg-card text-muted-foreground hover:bg-muted hover:text-foreground transition cursor-pointer"
              :aria-label="$t('Fermer')"
            >
              <X class="h-4 w-4" />
            </button>
          </div>
        </div>

        <!-- Chargement -->
        <div
          v-if="isLoading"
          class="flex flex-col items-center justify-center gap-2 py-14 text-xs text-muted-foreground"
        >
          <Loader2 class="h-5 w-5 animate-spin text-brand" />
          <span>{{ $t("Chargement du dossier...") }}</span>
        </div>

        <!-- Contenu du dossier -->
        <div
          v-else-if="detail"
          class="flex-1 min-h-0 divide-y divide-border overflow-y-auto"
        >
          <!-- 1. Identité -->
          <section class="flex items-start gap-4 p-4 sm:p-5">
            <div
              class="relative h-20 w-16 shrink-0 overflow-hidden rounded-[4px] border border-border bg-muted"
            >
              <img
                v-if="detail.candidat.photo_url"
                :src="detail.candidat.photo_url"
                :alt="$t('Photo d\'identité')"
                class="h-full w-full object-cover"
              />
              <span
                v-else
                class="flex h-full items-center justify-center text-muted-foreground"
              >
                <User class="h-5 w-5" />
              </span>
              <span
                v-if="detail.candidat.genre"
                class="absolute bottom-1 right-1 rounded bg-card/90 px-1 text-[9px] font-medium text-foreground"
              >
                {{ detail.candidat.genre }}
              </span>
            </div>

            <dl
              class="min-w-0 flex-1 grid grid-cols-1 gap-x-6 gap-y-2 text-xs sm:grid-cols-2"
            >
              <div
                v-for="i in infos"
                :key="i.label"
                class="flex items-center justify-between gap-2 min-w-0 rounded-[4px] border border-border/60 bg-muted/20 px-2.5 py-1.5"
              >
                <dt
                  class="flex items-center gap-1.5 text-[11px] text-muted-foreground shrink-0"
                >
                  <component :is="i.icon" class="h-3.5 w-3.5" />
                  {{ $t(i.label) }}
                </dt>
                <dd
                  class="truncate font-medium text-foreground"
                  :title="String(i.value)"
                >
                  {{ i.value }}
                </dd>
              </div>
            </dl>
          </section>

          <!-- 2. Identifiants de connexion plateforme élève -->
          <CandidateCredentialsSection :detail="detail" />

          <!-- 3. Situation financière -->
          <section class="p-4 sm:p-5">
            <div class="mb-3 flex items-center justify-between">
              <h3 class="text-sm font-semibold text-foreground">
                {{ $t("Situation financière") }}
              </h3>
              <span
                class="rounded-[3px] px-1.5 py-0.5 text-[10.5px] font-semibold tabular-nums"
                :class="
                  detail.dossier.solde_restant <= 0
                    ? 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-300'
                    : 'bg-muted text-muted-foreground'
                "
              >
                {{ pctPaye }} % {{ $t("réglé") }} · FCFA
              </span>
            </div>

            <div class="grid grid-cols-3 divide-x divide-border">
              <div class="pr-3">
                <p class="text-[11px] text-muted-foreground">
                  {{ $t("Forfait") }}
                </p>
                <p
                  class="mt-0.5 text-sm font-semibold tabular-nums text-foreground"
                >
                  {{ fcfa(detail.dossier.montant_total) }}
                </p>
              </div>
              <div class="px-3">
                <p class="text-[11px] text-muted-foreground">
                  {{ $t("Encaissé") }}
                </p>
                <p
                  class="mt-0.5 text-sm font-semibold tabular-nums text-brand-dark"
                >
                  {{ fcfa(encaisse) }}
                </p>
              </div>
              <div class="pl-3">
                <p class="text-[11px] text-muted-foreground">
                  {{
                    detail.dossier.solde_restant > 0
                      ? $t("Reste à payer")
                      : $t("Solde réglé")
                  }}
                </p>
                <p
                  class="mt-0.5 text-sm font-semibold tabular-nums"
                  :class="
                    detail.dossier.solde_restant > 0
                      ? 'text-amber-600'
                      : 'text-emerald-600 dark:text-emerald-400'
                  "
                >
                  {{ fcfa(detail.dossier.solde_restant) }}
                </p>
              </div>
            </div>

            <div
              class="mt-3 h-1 overflow-hidden rounded-full bg-muted"
              role="progressbar"
              :aria-valuenow="pctPaye"
              aria-valuemin="0"
              aria-valuemax="100"
              :aria-label="$t('Part du forfait réglée')"
            >
              <div
                class="h-full rounded-full bg-brand transition-all duration-500"
                :style="{ width: pctPaye + '%' }"
              />
            </div>
          </section>

          <!-- 4. Progression pédagogique -->
          <CandidateProgressSection
            :detail="detail"
            :pct-code="pctCode"
            :pct-conduite="pctConduite"
            :conduite-verrouillee="conduiteVerrouillee"
            :derogation-active="derogationActive"
            @open-override="store.isManagerOverrideModalOpen = true"
          />

          <!-- 5. Historique des encaissements -->
          <CandidatePaymentsHistory
            :paiements="detail.paiements || []"
            @reprint="store.reprintReceipt"
          />
        </div>

        <!-- Aucun détail -->
        <div
          v-else
          class="flex flex-col items-center justify-center gap-2 py-12 text-center text-xs text-muted-foreground"
        >
          <User class="h-7 w-7 text-muted-foreground/40" />
          <span>{{ $t("Impossible de charger le dossier de ce candidat.") }}</span>
        </div>
      </div>
    </div>

    <RegistrationContractModal
      v-if="isContractModalOpen"
      @close="isContractModalOpen = false"
    />
  </Teleport>
</template>
