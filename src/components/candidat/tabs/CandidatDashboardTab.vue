<script setup lang="ts">
import { ref, computed } from "vue";
import { useCoursCodeStore } from "../../../stores/coursCodeStore";
import { useLanguageStore } from "../../../stores/languageStore";
import type {
  SeanceConduite,
  CompetenceItem,
  ModeFormationTheorique,
} from "../../../types";
import type { CandidatMainTab } from "./CandidatNavTabs.vue";
import {
  Radio,
  Video,
  Car,
  ShieldCheck,
  Phone,
  MapPin,
  CalendarDays,
  Search,
  BookOpen,
  Wallet,
  Award,
  Folder,
  FileText,
  Film,
  Brain,
  ChevronRight,
  Receipt,
} from "lucide-vue-next";

export interface CandidatRecuItem {
  numero: string;
  date: string;
  heure: string;
  montant: number;
  mode: string;
  hash: string;
}

export interface CandidatProfileSummary {
  id: string;
  dossierId: string;
  nom: string;
  numeroDossier: string;
  telephone: string;
  formule: string;
  categoriePermis: string;
  agence: string;
  montantTotal: number;
  dejaPaye: number;
  soldeRestant: number;
  heuresCode: number;
  heuresCodeMax: number;
  heuresConduite: number;
  heuresConduiteMax: number;
  dernierTest: number;
  dateInscription: string;
  recus: CandidatRecuItem[];
  modeTheorique: ModeFormationTheorique;
}

export interface LiveLivretEval {
  sessionId: string;
  dossierId: string;
  candidatNom: string;
  kmDebut: number;
  kmFin: number;
  commentaire: string;
  competences: CompetenceItem[];
  hasSigned: boolean;
  updatedAt: string;
}

const props = withDefaults(
  defineProps<{
    candidat: CandidatProfileSummary;
    liveLivretEvaluation: LiveLivretEval | null;
    seancesConduite: SeanceConduite[];
    lastQuizScore: number | null;
    epreuvesCount?: number;
    supportsCount?: number;
    videosCount?: number;
    quizzesCount?: number;
  }>(),
  {
    epreuvesCount: 0,
    supportsCount: 0,
    videosCount: 0,
    quizzesCount: 0,
  },
);

const emit = defineEmits<{
  (e: "open-cours"): void;
  (e: "open-tab", tab: CandidatMainTab): void;
  (e: "open-reservation"): void;
  (e: "start-payment", provider: string): void;
}>();

const searchQuery = ref("");

const coursStore = useCoursCodeStore();
const languageStore = useLanguageStore();
const t = (text: string) => languageStore.t(text);

const SEUIL_EXAMEN = 35;

const modeLabels = computed<Record<string, string>>(() => ({
  ESPECES: t("Espèces"),
  WAVE: "Wave",
  ORANGE_MONEY: "Orange Money",
  MTN_MOMO: "MTN MoMo",
  MOOV: "Moov Money",
  VIREMENT: t("Virement"),
}));

const paymentProviders = [
  { label: "Wave", dot: "bg-sky-500" },
  { label: "Orange Money", dot: "bg-orange-500" },
  { label: "MTN MoMo", dot: "bg-yellow-400" },
];

const pct = (value: number, max: number) =>
  max > 0 ? Math.round((value / max) * 100) : 0;
const fcfa = (n: number) => n.toLocaleString("fr-FR");

const initiales = computed(() =>
  props.candidat.nom
    .split(" ")
    .slice(0, 2)
    .map((p) => p.charAt(0))
    .join(""),
);

const score = computed(
  () => props.lastQuizScore ?? props.candidat.dernierTest ?? 0,
);
const eligible = computed(() => score.value >= SEUIL_EXAMEN);

const moduleCards = computed(() => {
  const c = props.candidat;
  const conduitePct = pct(c.heuresConduite, c.heuresConduiteMax);
  const codePct = pct(c.heuresCode, c.heuresCodeMax);
  const paiementPct = pct(c.dejaPaye, c.montantTotal);
  const quizPct = score.value > 0 ? pct(score.value, 40) : 0;

  return [
    {
      key: "conduite",
      featured: true,
      tag: `${c.heuresConduite}/${c.heuresConduiteMax} h`,
      title: t("Conduite"),
      subtitle: `${t("Permis")} ${c.categoriePermis}`,
      icon: Car,
      progress: conduitePct,
      onClick: () => emit("open-reservation"),
    },
    {
      key: "code",
      featured: false,
      tag: `${c.heuresCode}/${c.heuresCodeMax} h`,
      title: t("Code Route"),
      subtitle: t("Cours & Visio"),
      icon: BookOpen,
      progress: codePct,
      onClick: () => emit("open-cours"),
    },
    {
      key: "solde",
      featured: false,
      tag: `${fcfa(c.soldeRestant)} F`,
      title: t("Règlement"),
      subtitle: `${fcfa(c.dejaPaye)} F ${t("payés")}`,
      icon: Wallet,
      progress: paiementPct,
      onClick: () => emit("open-tab", "historique"),
    },
    {
      key: "quiz",
      featured: false,
      tag: score.value > 0 ? `${score.value}/40` : t("À passer"),
      title: t("Quiz & Tests"),
      subtitle: eligible.value ? t("Éligible examen") : t("Entraînement"),
      icon: Award,
      progress: quizPct,
      onClick: () => emit("open-tab", "quiz"),
    },
  ];
});

const quickFolders = computed(() => [
  {
    id: "supports" as CandidatMainTab,
    label: t("Supports PDF"),
    meta: `${props.supportsCount} ${t("document(s)")}`,
    icon: FileText,
  },
  {
    id: "epreuves" as CandidatMainTab,
    label: t("Épreuves"),
    meta: `${props.epreuvesCount} ${t("sujet(s)")}`,
    icon: Folder,
  },
  {
    id: "tutoriels" as CandidatMainTab,
    label: t("Tutoriels"),
    meta: `${props.videosCount} ${t("vidéo(s)")}`,
    icon: Film,
  },
  {
    id: "quiz" as CandidatMainTab,
    label: t("Quiz Moniteur"),
    meta: `${props.quizzesCount} ${t("quiz")}`,
    icon: Brain,
  },
]);

const filteredSeances = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return props.seancesConduite;
  return props.seancesConduite.filter(
    (s) =>
      s.date_seance.toLowerCase().includes(q) ||
      (s.moniteur_nom || "").toLowerCase().includes(q) ||
      (s.vehicule_modele || "").toLowerCase().includes(q),
  );
});

const filteredRecus = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  if (!q) return props.candidat.recus;
  return props.candidat.recus.filter(
    (r) =>
      r.numero.toLowerCase().includes(q) ||
      r.date.toLowerCase().includes(q) ||
      r.mode.toLowerCase().includes(q),
  );
});

const infos = computed(() => {
  const c = props.candidat;
  return [
    {
      icon: Phone,
      label: t("Téléphone WhatsApp"),
      value: c.telephone || t("Non renseigné"),
    },
    { icon: MapPin, label: t("Auto-École"), value: c.agence },
    {
      icon: CalendarDays,
      label: t("Inscrit le"),
      value: c.dateInscription,
    },
  ];
});
</script>

<template>
  <div class="space-y-4">
    <!-- Bannière Temps Réel : Émargement & Évaluation REMC en direct par le Moniteur -->
    <div
      v-if="liveLivretEvaluation"
      class="rounded-[3px] border border-emerald-500/40 bg-emerald-500/5 p-3.5 md:p-4 space-y-3"
    >
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <span
            class="inline-flex items-center gap-1.5 rounded-full bg-emerald-500/20 px-2.5 py-0.5 text-[10px] font-bold uppercase tracking-wider text-emerald-700 dark:text-emerald-300"
          >
            <Radio class="h-3 w-3" />
            {{ $t("Émargement & Livret REMC en direct") }}
          </span>
          <span class="text-xs font-semibold text-foreground">
            {{ $t("Votre moniteur évalue actuellement votre séance de conduite") }}
          </span>
        </div>
        <span class="font-mono text-[11px] text-muted-foreground">
          {{ $t("Mis à jour à") }} {{ liveLivretEvaluation.updatedAt }} · +{{
            Math.max(
              0,
              liveLivretEvaluation.kmFin - liveLivretEvaluation.kmDebut,
            )
          }}
          {{ $t("km parcourus") }}
        </span>
      </div>

      <div
        v-if="liveLivretEvaluation.competences.length"
        class="grid grid-cols-1 gap-2 sm:grid-cols-2 lg:grid-cols-3"
      >
        <div
          v-for="comp in liveLivretEvaluation.competences"
          :key="comp.id"
          class="flex items-center justify-between gap-2 rounded border border-border bg-card px-2.5 py-1.5 text-xs"
        >
          <span class="truncate font-medium text-foreground">
            {{ comp.code }} · {{ $td(comp.libelle) }}
          </span>
          <span
            class="shrink-0 rounded px-1.5 py-0.5 text-[10px] font-bold"
            :class="{
              'bg-destructive/15 text-destructive': comp.niveau === 1,
              'bg-amber-500/15 text-amber-600': comp.niveau === 2,
              'bg-sky-500/15 text-sky-600': comp.niveau === 3,
              'bg-brand-light text-brand-dark': comp.niveau === 4,
            }"
          >
            {{ $t("Niv.") }} {{ comp.niveau }}/4
          </span>
        </div>
      </div>

      <p
        v-if="liveLivretEvaluation.commentaire"
        class="text-xs italic text-muted-foreground"
      >
        {{ $t("Observation du moniteur :") }} « {{ $td(liveLivretEvaluation.commentaire) }} »
      </p>
    </div>

    <!-- Barre de recherche compacte -->
    <div class="relative w-full sm:max-w-xs">
      <Search
        class="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground"
      />
      <input
        v-model="searchQuery"
        type="text"
        :placeholder="$t('Rechercher une séance, un reçu ou un horaire...')"
        class="h-8 w-full rounded-xl sm:rounded-[4px] border border-border/70 bg-muted/40 pl-8 pr-3 text-xs text-foreground placeholder:text-muted-foreground focus:border-brand focus:bg-card focus:outline-none transition"
      />
    </div>

    <!-- Bannière Prochain Cours Théorique ou Classe Virtuelle -->
    <div
      v-if="coursStore.prochaineSeanceEnLigne || coursStore.seances[0]"
      class="rounded-xl sm:rounded-[4px] border border-border bg-card p-3 flex items-center justify-between gap-3"
    >
      <div class="flex items-center gap-2.5 min-w-0">
        <div
          class="w-9 h-9 rounded-lg bg-brand/10 text-brand flex items-center justify-center shrink-0"
        >
          <Video class="w-4 h-4" />
        </div>
        <div class="min-w-0">
          <div class="flex items-center gap-1.5">
            <span class="text-[10px] font-semibold text-brand uppercase">
              {{
                (coursStore.prochaineSeanceEnLigne || coursStore.seances[0])
                  .type_seance === "EN_LIGNE"
                  ? $t("Prochain cours · Visio")
                  : $t("Prochain cours · Salle")
              }}
            </span>
            <span class="text-[10px] text-muted-foreground font-mono truncate">
              {{
                (coursStore.prochaineSeanceEnLigne || coursStore.seances[0])
                  .date_seance
              }}
              ·
              {{
                (coursStore.prochaineSeanceEnLigne || coursStore.seances[0])
                  .heure_debut
              }}
            </span>
          </div>
          <h4 class="text-xs font-semibold text-foreground truncate">
            {{
              $td((coursStore.prochaineSeanceEnLigne || coursStore.seances[0])
                .theme_traite)
            }}
          </h4>
        </div>
      </div>

      <button
        type="button"
        @click="emit('open-cours')"
        class="shrink-0 inline-flex h-7 items-center gap-1 rounded-full sm:rounded-[3px] bg-brand px-2.5 text-[10.5px] font-semibold text-white transition hover:bg-brand-dark cursor-pointer"
      >
        <span>{{ $t("Ouvrir") }}</span>
        <ChevronRight class="w-3 h-3" />
      </button>
    </div>

    <!-- Grille 2x2 compacte "Progression Formation" (style exact Image 2) -->
    <section class="space-y-2">
      <div class="flex items-center justify-between px-0.5">
        <h2 class="text-xs font-semibold text-foreground">
          {{ $t("Votre formation") }}
        </h2>
        <button
          type="button"
          @click="emit('open-tab', 'historique')"
          class="text-[10.5px] font-medium text-muted-foreground hover:text-foreground transition cursor-pointer"
        >
          {{ $t("Tout voir") }}
        </button>
      </div>

      <div class="grid grid-cols-2 gap-2.5 lg:grid-cols-4">
        <button
          v-for="card in moduleCards"
          :key="card.key"
          type="button"
          @click="card.onClick"
          class="rounded-xl sm:rounded-[4px] border p-3 text-left transition cursor-pointer focus:outline-none"
          :class="
            card.featured
              ? 'bg-brand text-white border-brand hover:bg-brand-dark'
              : 'bg-card text-foreground border-border hover:border-foreground/20'
          "
        >
          <div class="flex items-center justify-between gap-1">
            <span
              class="text-[10px] font-medium truncate"
              :class="card.featured ? 'text-white/80' : 'text-muted-foreground'"
            >
              {{ card.tag }}
            </span>
          </div>

          <div class="mt-2 flex items-center gap-2">
            <div
              class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg"
              :class="
                card.featured
                  ? 'bg-white/15 text-white'
                  : 'bg-muted text-brand'
              "
            >
              <component :is="card.icon" class="h-3.5 w-3.5" :stroke-width="1.9" />
            </div>
            <div class="min-w-0">
              <div class="truncate text-xs font-semibold leading-tight">
                {{ card.title }}
              </div>
              <div
                class="truncate text-[10px] leading-tight mt-0.5"
                :class="card.featured ? 'text-white/75' : 'text-muted-foreground'"
              >
                {{ card.subtitle }}
              </div>
            </div>
          </div>

          <div class="mt-2.5 space-y-1">
            <div class="flex items-center justify-between text-[9.5px]">
              <span
                :class="card.featured ? 'text-white/75' : 'text-muted-foreground'"
              >
                {{ $t("Progression") }}
              </span>
              <span class="font-semibold tabular-nums">
                {{ card.progress }}%
              </span>
            </div>
            <div
              class="h-1 w-full overflow-hidden rounded-full"
              :class="card.featured ? 'bg-white/25' : 'bg-muted'"
              role="progressbar"
              :aria-valuenow="card.progress"
              aria-valuemin="0"
              aria-valuemax="100"
            >
              <div
                class="h-full rounded-full transition-all duration-300"
                :class="card.featured ? 'bg-white' : 'bg-brand'"
                :style="{ width: card.progress + '%' }"
              />
            </div>
          </div>
        </button>
      </div>
    </section>

    <!-- Dossiers & Ressources pédagogiques (style Folders Image 2) -->
    <section class="space-y-2">
      <div class="flex items-center justify-between px-0.5">
        <h2 class="text-xs font-semibold text-foreground">
          {{ $t("Ressources & Dossiers") }}
        </h2>
        <button
          type="button"
          @click="emit('open-tab', 'downloads')"
          class="text-[10.5px] font-medium text-muted-foreground hover:text-foreground transition cursor-pointer"
        >
          {{ $t("Hors-ligne") }}
        </button>
      </div>

      <div class="flex gap-2.5 overflow-x-auto no-scrollbar pb-0.5 sm:grid sm:grid-cols-4">
        <button
          v-for="f in quickFolders"
          :key="f.id"
          type="button"
          @click="emit('open-tab', f.id)"
          class="min-w-[148px] sm:min-w-0 shrink-0 rounded-xl sm:rounded-[4px] border border-border bg-card px-3 py-2.5 flex items-center gap-2.5 text-left hover:bg-muted/40 transition cursor-pointer"
        >
          <div
            class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg bg-muted text-brand"
          >
            <component :is="f.icon" class="h-4 w-4" :stroke-width="1.8" />
          </div>
          <div class="min-w-0">
            <div class="truncate text-[11.5px] font-semibold text-foreground">
              {{ f.label }}
            </div>
            <div class="truncate text-[10px] text-muted-foreground">
              {{ f.meta }}
            </div>
          </div>
        </button>
      </div>
    </section>

    <!-- Contenu : reçus & conduite (gauche) · dossier & paiement (droite) -->
    <div class="grid grid-cols-1 items-start gap-4 lg:grid-cols-12">
      <!-- Reçus de paiement réels & séances conduite -->
      <section
        class="overflow-hidden rounded-[5px] border border-border bg-card lg:col-span-7"
      >
        <div class="flex items-center justify-between px-4 py-3">
          <h2 class="text-sm font-semibold text-foreground">
            {{ $t("Reçus de paiement officiels") }}
          </h2>
          <span class="text-xs text-muted-foreground"
            >{{ candidat.recus.length }} {{ $t("émis") }}</span
          >
        </div>

        <!-- Cartes reçus sur mobile (< md) style liste fine Image 2 -->
        <div class="md:hidden divide-y divide-border border-t border-border">
          <div
            v-if="filteredRecus.length === 0"
            class="px-4 py-5 text-center text-[11px] text-muted-foreground"
          >
            {{ $t("Aucun paiement enregistré pour ce dossier.") }}
          </div>
          <div
            v-for="rec in filteredRecus"
            :key="rec.numero"
            class="px-3.5 py-2.5 flex items-center justify-between gap-2.5 text-xs"
          >
            <div class="flex items-center gap-2.5 min-w-0">
              <div class="flex h-8 w-8 shrink-0 items-center justify-center rounded-full bg-muted text-brand">
                <Receipt class="h-3.5 w-3.5" />
              </div>
              <div class="min-w-0 space-y-0.5">
                <div class="font-mono text-[11.5px] font-semibold text-foreground truncate">
                  {{ rec.numero }}
                </div>
                <div class="text-[10px] text-muted-foreground truncate">
                  {{ rec.date }} · {{ modeLabels[rec.mode] ?? rec.mode }}
                </div>
              </div>
            </div>
            <div class="text-right shrink-0">
              <div class="text-xs font-semibold tabular-nums text-foreground">
                {{ fcfa(rec.montant) }} F
              </div>
              <div
                class="font-mono text-[9.5px] text-muted-foreground truncate max-w-[78px]"
              >
                {{ rec.hash }}
              </div>
            </div>
          </div>
        </div>

        <div class="hidden md:block overflow-x-auto">
          <table class="w-full text-left text-xs">
            <thead>
              <tr
                class="border-y border-border bg-muted/50 text-[11px] text-muted-foreground"
              >
                <th class="px-4 py-2 font-medium">{{ $t("Reçu") }}</th>
                <th class="px-3 py-2 font-medium">{{ $t("Mode") }}</th>
                <th class="px-3 py-2 text-right font-medium">{{ $t("Montant") }}</th>
                <th class="hidden px-4 py-2 font-medium sm:table-cell">
                  {{ $t("Réf. Transaction") }}
                </th>
              </tr>
            </thead>
            <tbody class="divide-y divide-border">
              <tr v-if="candidat.recus.length === 0">
                <td
                  colspan="4"
                  class="px-4 py-6 text-center text-xs text-muted-foreground"
                >
                  {{ $t("Aucun paiement enregistré pour ce dossier.") }}
                </td>
              </tr>
              <tr
                v-for="rec in candidat.recus"
                :key="rec.numero"
                class="transition hover:bg-muted/50"
              >
                <td class="px-4 py-2.5">
                  <div class="font-mono font-medium text-foreground">
                    {{ rec.numero }}
                  </div>
                  <div class="text-[11px] text-muted-foreground">
                    {{ rec.date }} · {{ rec.heure }}
                  </div>
                </td>
                <td class="px-3 py-2.5 text-foreground">
                  {{ modeLabels[rec.mode] ?? rec.mode }}
                </td>
                <td
                  class="px-3 py-2.5 text-right font-medium tabular-nums text-foreground"
                >
                  {{ fcfa(rec.montant) }} F
                </td>
                <td class="hidden px-4 py-2.5 sm:table-cell">
                  <span
                    class="block max-w-[120px] truncate font-mono text-[10px] text-muted-foreground"
                    :title="rec.hash"
                  >
                    {{ rec.hash }}
                  </span>
                </td>
              </tr>
            </tbody>
          </table>
        </div>

        <!-- Séances de conduite réservées & Livret en temps réel -->
        <div class="border-t border-border p-4 space-y-2.5 bg-muted/10">
          <div class="flex items-center justify-between">
            <h3
              class="text-xs font-bold uppercase tracking-wider text-foreground flex items-center gap-1.5"
            >
              <Car class="h-3.5 w-3.5 text-brand" />
              {{ $t("Séances de Conduite & Livret Temps Réel") }}
            </h3>
            <button
              type="button"
              @click="emit('open-reservation')"
              class="text-[11px] font-semibold text-brand-dark hover:underline cursor-pointer"
            >
              + {{ $t("Réserver un créneau") }}
            </button>
          </div>

          <div v-if="filteredSeances.length > 0" class="space-y-2">
            <div
              v-for="sc in filteredSeances"
              :key="sc.id"
              class="rounded-[4px] border border-border bg-card p-3 flex flex-col sm:flex-row sm:items-center justify-between gap-2 text-xs"
            >
              <div class="space-y-0.5">
                <div class="flex flex-wrap items-center gap-2">
                  <span
                    class="rounded bg-muted px-1.5 py-0.5 font-mono text-[10px] font-bold text-foreground"
                    >{{ sc.date_seance }}</span
                  >
                  <span class="font-mono font-bold text-foreground"
                    >{{ sc.heure_debut }} – {{ sc.heure_fin }}</span
                  >
                  <span
                    class="rounded-full px-2 py-0.5 text-[10px] font-bold"
                    :class="
                      sc.statut === 'EFFECTUE'
                        ? 'bg-emerald-500/15 text-emerald-700 dark:text-emerald-300'
                        : 'bg-sky-500/15 text-sky-600'
                    "
                  >
                    {{
                      sc.statut === "EFFECTUE"
                        ? $t("Émargée & Validée")
                        : $t("Programmée")
                    }}
                  </span>
                </div>
                <p class="text-[11px] text-muted-foreground">
                  {{ $t("Moniteur :") }} {{ sc.moniteur_nom || $t("Moniteur Assigné") }} ·
                  {{ $t("Véhicule :") }} {{ sc.vehicule_modele || $t("Véhicule École") }}
                  <span v-if="sc.vehicule_immatriculation">
                    ({{ sc.vehicule_immatriculation }})
                  </span>
                  <span v-if="sc.commentaire_moniteur">
                    · « {{ $td(sc.commentaire_moniteur) }} »</span
                  >
                </p>
              </div>
              <div
                class="text-right font-mono text-[11px] text-muted-foreground"
              >
                <span v-if="sc.km_fin && sc.km_debut">
                  +{{ Math.max(0, sc.km_fin - sc.km_debut) }} km
                </span>
                <span v-else>{{ sc.duree_minutes }} min</span>
              </div>
            </div>
          </div>
          <p v-else class="text-xs text-muted-foreground">
            {{ $t("Aucune séance de conduite planifiée aujourd'hui. Cliquez sur « Réserver une leçon » pour choisir un créneau.") }}
          </p>
        </div>
      </section>

      <!-- Colonne droite : Profil & Solde -->
      <div class="space-y-4 lg:col-span-5">
        <section class="rounded-[5px] border border-border bg-card p-4">
          <div class="flex items-center gap-3">
            <div
              class="flex h-9 w-9 shrink-0 items-center justify-center rounded-full bg-brand-light text-xs font-semibold text-brand-dark"
              aria-hidden="true"
            >
              {{ initiales }}
            </div>
            <div class="min-w-0 flex-1">
              <h2 class="truncate text-sm font-semibold text-foreground">
                {{ candidat.nom }}
              </h2>
              <p class="truncate text-xs text-muted-foreground">
                {{ $td(candidat.formule) }} ·
                <span class="font-mono font-medium">{{
                  candidat.numeroDossier
                }}</span>
              </p>
            </div>
            <span
              class="inline-flex shrink-0 items-center gap-1 rounded-full bg-brand-light px-2 py-0.5 text-[10px] font-medium text-brand-dark"
            >
              <ShieldCheck class="h-3 w-3" />
              {{ $t("Conforme") }}
            </span>
          </div>

          <dl class="mt-3 space-y-2 border-t border-border pt-3">
            <div
              v-for="i in infos"
              :key="i.label"
              class="flex items-center justify-between gap-3 text-xs"
            >
              <dt class="flex items-center gap-1.5 text-muted-foreground">
                <component :is="i.icon" class="h-3.5 w-3.5" />
                {{ i.label }}
              </dt>
              <dd class="truncate font-medium text-foreground">
                {{ i.value }}
              </dd>
            </div>
          </dl>
        </section>

        <section class="rounded-[5px] border border-border bg-card p-4">
          <template v-if="candidat.soldeRestant > 0">
            <div class="flex items-baseline justify-between gap-2">
              <h2 class="text-sm font-semibold text-foreground">
                {{ $t("Régler le solde") }}
              </h2>
              <span class="text-sm font-semibold tabular-nums text-foreground">
                {{ fcfa(candidat.soldeRestant) }} FCFA
              </span>
            </div>

            <div class="mt-3 grid grid-cols-3 gap-2">
              <button
                v-for="p in paymentProviders"
                :key="p.label"
                type="button"
                @click="emit('start-payment', p.label)"
                class="flex min-h-[42px] sm:min-h-0 sm:h-9 items-center justify-center gap-1.5 rounded-[3px] border border-border bg-card px-2 text-xs font-medium text-foreground transition hover:bg-muted focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-brand-dark/40"
              >
                <span
                  class="h-1.5 w-1.5 shrink-0 rounded-full"
                  :class="p.dot"
                />
                <span class="truncate">{{ p.label }}</span>
              </button>
            </div>
          </template>

          <div v-else class="flex items-center gap-2 text-xs text-brand-dark">
            <ShieldCheck class="h-4 w-4 shrink-0 text-brand-dark" />
            <span>{{ $t("Votre dossier est entièrement soldé. Félicitations !") }}</span>
          </div>
        </section>
      </div>
    </div>
  </div>
</template>
