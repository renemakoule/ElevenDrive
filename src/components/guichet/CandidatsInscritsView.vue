<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useGuichetStore } from "../../stores/guichetStore";
import { useAuthStore } from "../../stores/authStore";
import type { Candidat } from "../../types";
import ExportCandidatsButton from "../secretaire/ExportCandidatsButton.vue";
import CandidatDossierModal from "./dossier/CandidatDossierModal.vue";
import {
  Search,
  UserPlus,
  FileSpreadsheet,
  RefreshCw,
  Phone,
  GraduationCap,
  ChevronRight,
  ArrowUpDown,
} from "lucide-vue-next";

const guichetStore = useGuichetStore();
const authStore = useAuthStore();

const searchQuery = ref("");
const statusFilter = ref<
  "ALL" | "EN_COURS" | "PREPARE_EXAMEN" | "ADMIS" | "SOLDE" | "IMPAYE"
>("ALL");
const sortBy = ref<"DATE_DESC" | "DATE_ASC" | "ALPHA_ASC" | "ALPHA_DESC">(
  "ALPHA_ASC",
);
const isRefreshing = ref(false);
const isDossierModalOpen = ref(false);
const isDossierLoading = ref(false);

const loadCandidats = async () => {
  isRefreshing.value = true;
  try {
    await Promise.all([
      guichetStore.search(searchQuery.value.trim()),
      guichetStore.formules.length === 0
        ? guichetStore.loadFormules()
        : Promise.resolve(),
    ]);
  } finally {
    isRefreshing.value = false;
  }
};

onMounted(() => {
  if (guichetStore.searchResults.length === 0) {
    loadCandidats();
  }
});

const candidats = computed(() => guichetStore.searchResults || []);

const filteredCandidats = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  const list = candidats.value.filter((c) => {
    if (statusFilter.value === "SOLDE" && (c.solde_restant ?? 0) > 0) {
      return false;
    }
    if (statusFilter.value === "IMPAYE" && (c.solde_restant ?? 0) <= 0) {
      return false;
    }
    if (
      (statusFilter.value === "EN_COURS" ||
        statusFilter.value === "PREPARE_EXAMEN" ||
        statusFilter.value === "ADMIS") &&
      c.statut_dossier !== statusFilter.value
    ) {
      return false;
    }
    if (!q) return true;
    const fullName = `${c.nom || ""} ${c.prenoms || ""}`.toLowerCase();
    return (
      fullName.includes(q) ||
      (c.numero_dossier || "").toLowerCase().includes(q) ||
      (c.telephone_whatsapp || "").toLowerCase().includes(q) ||
      (c.numero_piece_id || "").toLowerCase().includes(q)
    );
  });

  return [...list].sort((a, b) => {
    if (sortBy.value === "ALPHA_ASC" || sortBy.value === "ALPHA_DESC") {
      const nameA = `${a.nom || ""} ${a.prenoms || ""}`.trim();
      const nameB = `${b.nom || ""} ${b.prenoms || ""}`.trim();
      const cmp = nameA.localeCompare(nameB, "fr", { sensitivity: "base" });
      return sortBy.value === "ALPHA_ASC" ? cmp : -cmp;
    }
    const timeA = a.created_at ? new Date(a.created_at).getTime() : 0;
    const timeB = b.created_at ? new Date(b.created_at).getTime() : 0;
    return sortBy.value === "DATE_ASC" ? timeA - timeB : timeB - timeA;
  });
});

const fcfa = (n?: number | null) => (n ?? 0).toLocaleString("fr-FR");

const initiales = (c: Candidat) =>
  `${c.nom?.charAt(0) ?? ""}${c.prenoms?.charAt(0) ?? ""}`.toUpperCase() || "?";

const statutLabel = (c: Candidat) => {
  const map: Record<string, string> = {
    EN_COURS: "En formation",
    PREPARE_EXAMEN: "Prêt examen",
    ADMIS: "Admis",
    AJOURNE: "Ajourné",
    ABANDONNE: "Abandonné",
  };
  return (
    map[c.statut_dossier || ""] || c.statut_dossier || "En formation"
  );
};

const openDossier = async (c: Candidat) => {
  if (authStore.currentRole === "secretaire") {
    await guichetStore.selectCandidat(c.id);
    authStore.setActiveSection("guichet");
    return;
  }
  isDossierModalOpen.value = true;
  isDossierLoading.value = true;
  try {
    await guichetStore.selectCandidat(c.id);
  } finally {
    isDossierLoading.value = false;
  }
};
</script>

<template>
  <div class="space-y-4">
    <!-- En-tête -->
    <header
      class="flex flex-col gap-2.5 sm:flex-row sm:items-center sm:justify-between"
    >
      <div class="min-w-0">
        <div class="flex items-center gap-2">
          <GraduationCap class="h-4 w-4 text-brand shrink-0" />
          <h1 class="text-sm sm:text-base font-semibold text-foreground">
            {{ $t("Candidats inscrits") }}
          </h1>
          <span
            class="rounded-[3px] border border-border bg-muted px-1.5 py-0.5 font-mono text-[10px] font-semibold text-foreground"
          >
            {{ filteredCandidats.length }}
          </span>
        </div>
        <p class="text-[11px] sm:text-xs text-muted-foreground mt-0.5">
          {{ $t("Liste complète des apprenants enregistrés dans votre établissement, dossiers et soldes de formation.") }}
        </p>
      </div>

      <div class="flex flex-wrap items-center gap-2">
        <button
          type="button"
          @click="loadCandidats"
          :disabled="isRefreshing"
          class="inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border bg-card px-2.5 text-xs font-medium text-foreground hover:bg-muted transition disabled:opacity-50 cursor-pointer"
        >
          <RefreshCw
            class="h-3.5 w-3.5"
            :class="{ 'animate-spin': isRefreshing }"
          />
          <span class="hidden sm:inline">{{ $t("Actualiser") }}</span>
        </button>

        <ExportCandidatsButton :candidats="filteredCandidats" />

        <button
          v-if="authStore.currentRole === 'secretaire'"
          type="button"
          @click="guichetStore.isImportCandidatesModalOpen = true"
          class="inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border bg-card px-2.5 text-xs font-medium text-foreground hover:bg-muted transition cursor-pointer"
        >
          <FileSpreadsheet class="h-3.5 w-3.5 text-brand" />
          <span>{{ $t("Importer Excel") }}</span>
        </button>

        <button
          v-if="authStore.currentRole === 'secretaire'"
          type="button"
          @click="guichetStore.isNewCandidateModalOpen = true"
          class="inline-flex h-8 items-center gap-1.5 rounded-[4px] bg-brand px-3 text-xs font-semibold text-white hover:bg-brand-dark transition cursor-pointer"
        >
          <UserPlus class="h-3.5 w-3.5" />
          <span>{{ $t("Nouveau candidat") }}</span>
        </button>
      </div>
    </header>

    <!-- Barre de recherche et filtres -->
    <div
      class="flex flex-col gap-2.5 sm:flex-row sm:items-center sm:justify-between"
    >
      <div class="flex flex-wrap items-center gap-2 w-full sm:w-auto">
        <div class="relative flex-1 sm:w-64 sm:flex-initial">
          <Search
            class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground"
          />
          <input
            v-model="searchQuery"
            type="text"
            :placeholder="$t('Rechercher nom, dossier, téléphone...')"
            class="h-8 w-full rounded-[4px] border border-border bg-card pl-8 pr-3 text-xs text-foreground placeholder:text-muted-foreground focus:border-brand focus:outline-none"
          />
        </div>

        <div class="relative shrink-0">
          <ArrowUpDown
            class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground"
          />
          <select
            v-model="sortBy"
            :aria-label="$t('Trier les candidats')"
            class="h-8 rounded-[4px] border border-border bg-card pl-8 pr-7 text-xs font-medium text-foreground focus:border-brand focus:outline-none cursor-pointer"
          >
            <option value="ALPHA_ASC">{{ $t("Nom A → Z") }}</option>
            <option value="ALPHA_DESC">{{ $t("Nom Z → A") }}</option>
            <option value="DATE_DESC">{{ $t("Plus récents") }}</option>
            <option value="DATE_ASC">{{ $t("Plus anciens") }}</option>
          </select>
        </div>
      </div>

      <div class="flex flex-wrap items-center gap-1 rounded-[4px] border border-border bg-muted/40 p-0.5 text-[11px]">
        <button
          v-for="tab in [
            { id: 'ALL', label: 'Tous' },
            { id: 'EN_COURS', label: 'En formation' },
            { id: 'PREPARE_EXAMEN', label: 'Prêt examen' },
            { id: 'ADMIS', label: 'Admis' },
            { id: 'SOLDE', label: 'Soldés' },
            { id: 'IMPAYE', label: 'Impayés' },
          ]"
          :key="tab.id"
          type="button"
          @click="statusFilter = tab.id as any"
          class="rounded-[3px] px-2.5 py-1 font-medium transition cursor-pointer"
          :class="
            statusFilter === tab.id
              ? 'bg-card text-foreground border border-border font-semibold'
              : 'text-muted-foreground hover:text-foreground border border-transparent'
          "
        >
          {{ $t(tab.label) }}
        </button>
      </div>
    </div>

    <!-- Liste des candidats -->
    <div class="rounded-[4px] border border-border bg-card overflow-hidden">
      <div
        v-if="filteredCandidats.length === 0"
        class="px-4 py-10 text-center text-xs text-muted-foreground"
      >
        {{ $t("Aucun candidat inscrit ne correspond à votre recherche.") }}
      </div>

      <!-- Mobile (< md) -->
      <div v-else class="md:hidden divide-y divide-border">
        <button
          v-for="c in filteredCandidats"
          :key="c.id"
          type="button"
          @click="openDossier(c)"
          class="w-full px-3.5 py-2.5 flex items-center justify-between gap-2.5 text-left hover:bg-muted/40 transition"
        >
          <div class="flex items-center gap-2.5 min-w-0">
            <div
              class="h-8 w-8 rounded-full border border-border bg-muted flex items-center justify-center text-[11px] font-semibold text-foreground overflow-hidden shrink-0"
            >
              <img
                v-if="c.photo_url"
                :src="c.photo_url"
                :alt="c.nom"
                class="h-full w-full object-cover"
              />
              <span v-else>{{ initiales(c) }}</span>
            </div>
            <div class="min-w-0">
              <div class="truncate text-xs font-semibold text-foreground">
                {{ c.nom }} {{ c.prenoms }}
              </div>
              <div class="truncate text-[10.5px] text-muted-foreground font-mono">
                {{ c.numero_dossier || $t("En attente") }} ·
                {{ c.formule_nom ? $td(c.formule_nom) : $t("Forfait") }}
              </div>
            </div>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <span
              class="rounded-[3px] px-1.5 py-0.5 text-[10px] font-semibold border"
              :class="
                (c.solde_restant ?? 0) <= 0
                  ? 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-300 border-emerald-500/30'
                  : 'bg-amber-500/10 text-amber-700 dark:text-amber-300 border-amber-500/30'
              "
            >
              {{
                (c.solde_restant ?? 0) <= 0
                  ? $t("Soldé")
                  : `${fcfa(c.solde_restant)} F`
              }}
            </span>
            <ChevronRight class="h-3.5 w-3.5 text-muted-foreground" />
          </div>
        </button>
      </div>

      <!-- Desktop (>= md) -->
      <div v-if="filteredCandidats.length > 0" class="hidden md:block overflow-x-auto">
        <table class="w-full text-left text-xs border-collapse">
          <thead>
            <tr
              class="border-b border-border bg-muted/40 text-[11px] text-muted-foreground font-medium whitespace-nowrap"
            >
              <th class="px-4 py-2.5">{{ $t("Candidat") }}</th>
              <th class="px-3 py-2.5">{{ $t("N° Dossier") }}</th>
              <th class="px-3 py-2.5">{{ $t("Téléphone") }}</th>
              <th class="px-3 py-2.5">{{ $t("Forfait") }}</th>
              <th class="px-3 py-2.5">{{ $t("Statut") }}</th>
              <th class="px-3 py-2.5 text-right">{{ $t("Solde restant") }}</th>
              <th class="px-4 py-2.5 text-right">{{ $t("Inscription") }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-border">
            <tr
              v-for="c in filteredCandidats"
              :key="c.id"
              @click="openDossier(c)"
              class="hover:bg-muted/40 transition cursor-pointer"
            >
              <td class="px-4 py-2.5 align-middle whitespace-nowrap">
                <div class="flex items-center gap-2.5">
                  <div
                    class="h-7 w-7 rounded-full border border-border bg-muted flex items-center justify-center text-[10px] font-semibold text-foreground overflow-hidden shrink-0"
                  >
                    <img
                      v-if="c.photo_url"
                      :src="c.photo_url"
                      :alt="c.nom"
                      class="h-full w-full object-cover"
                    />
                    <span v-else>{{ initiales(c) }}</span>
                  </div>
                  <span class="font-semibold text-foreground truncate max-w-[200px]">
                    {{ c.nom }} {{ c.prenoms }}
                  </span>
                </div>
              </td>
              <td class="px-3 py-2.5 align-middle whitespace-nowrap font-mono text-[11px] text-muted-foreground">
                {{ c.numero_dossier || $t("En attente") }}
              </td>
              <td class="px-3 py-2.5 align-middle whitespace-nowrap font-mono text-[11px] text-foreground tabular-nums">
                <span class="inline-flex items-center gap-1">
                  <Phone class="h-3 w-3 text-muted-foreground shrink-0" />
                  {{ c.telephone_whatsapp || "—" }}
                </span>
              </td>
              <td class="px-3 py-2.5 align-middle text-foreground max-w-[220px] truncate" :title="c.formule_nom || $t('Non assignée')">
                {{ c.formule_nom ? $td(c.formule_nom) : $t("Non assignée") }}
              </td>
              <td class="px-3 py-2.5 align-middle whitespace-nowrap">
                <span
                  class="inline-flex items-center rounded-[3px] border border-border bg-muted/50 px-1.5 py-0.5 text-[10px] font-medium text-foreground"
                >
                  {{ $t(statutLabel(c)) }}
                </span>
              </td>
              <td class="px-3 py-2.5 align-middle whitespace-nowrap text-right font-mono font-semibold tabular-nums">
                <span
                  :class="
                    (c.solde_restant ?? 0) <= 0
                      ? 'text-emerald-600 dark:text-emerald-400'
                      : 'text-amber-600 dark:text-amber-400'
                  "
                >
                  {{
                    (c.solde_restant ?? 0) <= 0
                      ? $t("Soldé")
                      : `${fcfa(c.solde_restant)} FCFA`
                  }}
                </span>
              </td>
              <td class="px-4 py-2.5 align-middle whitespace-nowrap text-right font-mono text-[11px] text-muted-foreground tabular-nums">
                {{
                  c.created_at
                    ? new Date(c.created_at).toLocaleDateString("fr-FR")
                    : "—"
                }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </div>

    <CandidatDossierModal
      :is-open="isDossierModalOpen"
      :is-loading="isDossierLoading"
      @close="isDossierModalOpen = false"
    />
  </div>
</template>
