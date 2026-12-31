<script setup lang="ts">
import { computed } from "vue";
import {
  LayoutGrid,
  Video,
  FileText,
  Film,
  BookOpen,
  Brain,
  DownloadCloud,
  History,
} from "lucide-vue-next";

export type CandidatMainTab =
  | "dashboard"
  | "cours"
  | "supports"
  | "tutoriels"
  | "epreuves"
  | "quiz"
  | "downloads"
  | "historique";

const props = defineProps<{
  modelValue: CandidatMainTab;
  studentCategory: string;
  coursCount: number;
  supportsCount: number;
  videosCount: number;
  epreuvesCount: number;
  quizzesCount: number;
  downloadsCount: number;
}>();

const emit = defineEmits<{
  (e: "update:modelValue", tab: CandidatMainTab): void;
}>();

const tabs = computed(() => [
  {
    id: "dashboard" as CandidatMainTab,
    label: "Tableau de Bord & Reçus",
    icon: LayoutGrid,
    iconClass: "text-brand",
    count: undefined,
    activeBadgeClass: "",
  },
  {
    id: "cours" as CandidatMainTab,
    label: "Cours & Visio",
    icon: Video,
    iconClass: "text-sky-500",
    count: props.coursCount > 0 ? props.coursCount : undefined,
    activeBadgeClass: "bg-sky-500/20 text-sky-600 dark:text-sky-300",
  },
  {
    id: "supports" as CandidatMainTab,
    label: "Supports & Livrets",
    icon: FileText,
    iconClass: "text-emerald-600",
    count: props.supportsCount,
    activeBadgeClass:
      props.supportsCount > 0
        ? "bg-emerald-500/20 text-emerald-700 dark:text-emerald-300"
        : "bg-muted text-muted-foreground",
  },
  {
    id: "tutoriels" as CandidatMainTab,
    label: "Tutoriels Vidéo",
    icon: Film,
    iconClass: "text-red-500",
    count: props.videosCount,
    activeBadgeClass:
      props.videosCount > 0
        ? "bg-red-500/20 text-red-700 dark:text-red-300"
        : "bg-muted text-muted-foreground",
  },
  {
    id: "epreuves" as CandidatMainTab,
    label: "Mes Épreuves PDF",
    icon: BookOpen,
    iconClass: "text-brand",
    count: props.epreuvesCount,
    activeBadgeClass:
      props.epreuvesCount > 0
        ? "bg-brand text-white"
        : "bg-muted text-muted-foreground",
  },
  {
    id: "quiz" as CandidatMainTab,
    label: "Quiz du Moniteur",
    icon: Brain,
    iconClass: "text-brand",
    count: props.quizzesCount,
    activeBadgeClass:
      props.quizzesCount > 0
        ? "bg-brand text-white"
        : "bg-muted text-muted-foreground",
  },
  {
    id: "downloads" as CandidatMainTab,
    label: "Hors-Ligne",
    icon: DownloadCloud,
    iconClass: "text-emerald-600",
    count: props.downloadsCount,
    activeBadgeClass:
      props.downloadsCount > 0
        ? "bg-emerald-500/20 text-emerald-700 dark:text-emerald-300"
        : "bg-muted text-muted-foreground",
  },
  {
    id: "historique" as CandidatMainTab,
    label: "Mon Historique",
    icon: History,
    iconClass: "text-brand",
    count: undefined,
    activeBadgeClass: "",
  },
]);
</script>

<template>
  <div
    class="flex items-center gap-1.5 sm:space-x-1.5 border-0 sm:border sm:border-border bg-transparent sm:bg-muted/15 p-0 sm:p-1 rounded-none sm:rounded-[3px] shrink-0 overflow-x-auto no-scrollbar pb-0.5 sm:pb-1"
  >
    <button
      v-for="tab in tabs"
      :key="tab.id"
      type="button"
      @click="emit('update:modelValue', tab.id)"
      class="flex items-center space-x-1.5 h-7 sm:h-auto px-2.5 sm:px-3 py-1 sm:py-1.5 rounded-full sm:rounded-[3px] text-[11px] sm:text-xs font-medium sm:font-semibold transition shrink-0"
      :class="
        modelValue === tab.id
          ? 'bg-brand/12 text-brand border border-brand/30 sm:bg-card sm:text-foreground sm:border-border'
          : 'bg-muted/40 sm:bg-transparent text-muted-foreground hover:text-foreground border border-border/40 sm:border-transparent'
      "
    >
      <component :is="tab.icon" class="w-3 h-3 sm:w-3.5 sm:h-3.5" :class="tab.iconClass" />
      <span>{{ $t(tab.label) }}<template v-if="tab.id === 'epreuves'"> ({{ $t("Permis") }} {{ studentCategory }})</template></span>
      <span
        v-if="tab.count !== undefined"
        class="px-1.5 py-0.2 rounded-full text-[9.5px] sm:text-[10px] font-bold"
        :class="tab.activeBadgeClass"
      >
        {{ tab.count }}
      </span>
    </button>
  </div>
</template>
