<script setup lang="ts">
import type { EpreuvePdf } from "../../../types";
import { useEpreuvesStore } from "../../../stores/epreuvesStore";
import { useOfflineDownloadsStore } from "../../../stores/offlineDownloadsStore";
import {
  BookOpen,
  CheckCircle2,
  Lock,
  FileText,
  Clock,
  HelpCircle,
  Eye,
  DownloadCloud,
} from "lucide-vue-next";

defineProps<{
  studentCategory: string;
  epreuves: EpreuvePdf[];
}>();

const epreuvesStore = useEpreuvesStore();
const offlineStore = useOfflineDownloadsStore();
</script>

<template>
  <div class="space-y-4">
    <!-- Bannière explicative & Catégorie active -->
    <div
      class="p-3 sm:p-4 rounded-xl sm:rounded-[4px] bg-card border border-border flex flex-col sm:flex-row items-start sm:items-center justify-between gap-2.5"
    >
      <div class="flex items-center space-x-2.5">
        <div
          class="w-8 h-8 sm:w-9 sm:h-9 rounded-lg sm:rounded-[4px] bg-brand/10 text-brand flex items-center justify-center shrink-0"
        >
          <BookOpen class="w-4 h-4 text-brand" />
        </div>
        <div>
          <div class="flex items-center gap-1.5 flex-wrap">
            <h2 class="text-xs sm:text-sm font-bold text-foreground">
              {{ $t("Annales & Épreuves") }} · {{ $t("Permis") }} {{ studentCategory }}
            </h2>
            <span
              class="inline-flex items-center gap-1 text-[9.5px] font-semibold px-1.5 py-0.5 rounded-full bg-emerald-500/10 text-emerald-600"
            >
              <CheckCircle2 class="w-2.5 h-2.5" /> {{ $t("Actif") }}
            </span>
          </div>
          <p class="text-[11px] text-muted-foreground mt-0.5">
            {{ $t("Sujets d'examens théoriques mis à disposition par votre auto-école.") }}
          </p>
        </div>
      </div>

      <div
        class="px-2 py-1 rounded-lg sm:rounded-[4px] bg-muted/50 border border-border text-[10.5px] text-muted-foreground flex items-center gap-1.5 shrink-0"
      >
        <Lock class="w-3 h-3 text-brand" />
        <span>{{ $t("Permis") }} <strong>{{ studentCategory }}</strong></span>
      </div>
    </div>

    <!-- Aucune épreuve -->
    <div
      v-if="epreuves.length === 0"
      class="p-12 text-center rounded-[4px] border border-dashed border-border bg-card space-y-2"
    >
      <FileText class="w-10 h-10 text-muted-foreground/40 mx-auto" />
      <h3 class="text-sm font-semibold text-foreground">
        {{ $t("Aucune épreuve disponible pour le Permis") }} {{ studentCategory }}
      </h3>
      <p class="text-xs text-muted-foreground max-w-md mx-auto">
        {{ $t("Votre auto-école n'a pas encore téléversé d'épreuve pour cette catégorie. Vos moniteurs et votre secrétariat en ajouteront prochainement.") }}
      </p>
    </div>

    <!-- Grille des épreuves PDF -->
    <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-4">
      <div
        v-for="ep in epreuves"
        :key="ep.id"
        class="p-4 rounded-[4px] bg-card border border-border hover:border-brand-border/60 transition shadow-xs flex flex-col justify-between space-y-3"
      >
        <div class="space-y-2">
          <div class="flex items-center justify-between gap-2">
            <span
              class="inline-flex items-center text-[10px] font-bold px-2 py-0.5 rounded-[4px] bg-brand-light text-brand-dark border border-brand-border uppercase tracking-wider"
            >
              {{ $t("Permis") }} {{ ep.categorie_permis }}
            </span>

            <span
              v-if="ep.avec_corrige"
              class="inline-flex items-center gap-1 text-[10px] font-medium text-emerald-600 dark:text-emerald-400 bg-emerald-500/10 px-1.5 py-0.5 rounded border border-emerald-500/20"
            >
              <CheckCircle2 class="w-3 h-3" /> {{ $t("Corrigé inclus") }}
            </span>
            <span
              v-else
              class="text-[10px] text-muted-foreground bg-muted px-1.5 py-0.5 rounded"
            >
              {{ $t("Sujet d'examen blanc") }}
            </span>
          </div>

          <h3 class="text-xs sm:text-sm font-bold text-foreground leading-snug">
            {{ $td(ep.titre) }}
          </h3>

          <p v-if="ep.description" class="text-xs text-muted-foreground line-clamp-2">
            {{ $td(ep.description) }}
          </p>
        </div>

        <div
          class="space-y-2 pt-2 border-t border-border text-[11px] text-muted-foreground"
        >
          <div class="flex items-center justify-between">
            <span class="flex items-center gap-1">
              <Clock class="w-3.5 h-3.5" /> {{ ep.duree_minutes }} {{ $t("minutes") }}
            </span>
            <span class="flex items-center gap-1">
              <HelpCircle class="w-3.5 h-3.5" />
              {{ ep.nombre_questions }} {{ $t("questions") }}
            </span>
            <span class="font-mono text-[10px]">
              {{ ep.fichier_taille || "PDF" }}
            </span>
          </div>

          <div class="text-[10px]">
            {{ $t("Session :") }}
            <strong class="text-foreground">{{ ep.session || ep.annee }}</strong>
          </div>
        </div>

        <div class="pt-2 flex items-center gap-2 border-t border-border">
          <button
            type="button"
            @click="epreuvesStore.previewPdf(ep)"
            class="flex-1 flex items-center justify-center space-x-1.5 px-3 py-1.5 rounded-[4px] bg-brand hover:bg-brand-dark text-white font-bold text-xs transition"
          >
            <Eye class="w-3.5 h-3.5" />
            <span>{{ $t("Consulter le Sujet") }}</span>
          </button>

          <button
            type="button"
            @click="offlineStore.downloadEpreuve(ep)"
            class="flex items-center justify-center p-1.5 rounded-[4px] border transition cursor-pointer shrink-0"
            :class="
              offlineStore.isDownloaded(ep.id)
                ? 'border-emerald-500/40 bg-emerald-500/10 text-emerald-600'
                : 'border-border hover:bg-muted text-muted-foreground hover:text-foreground'
            "
            :title="
              offlineStore.isDownloaded(ep.id)
                ? $t('Disponible hors-ligne')
                : $t('Conserver pour révision hors-ligne sans connexion')
            "
          >
            <component
              :is="offlineStore.isDownloaded(ep.id) ? CheckCircle2 : DownloadCloud"
              class="w-3.5 h-3.5"
            />
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

