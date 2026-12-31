<script setup lang="ts">
import { Radio, BookOpen, Brain, CalendarPlus } from "lucide-vue-next";

defineProps<{
  isRecusSection: boolean;
  isWsConnected: boolean;
  lastRealtimeSyncAt: string;
  hasActiveCand: boolean;
  epreuvesCount: number;
  quizzesCount: number;
}>();

const emit = defineEmits<{
  (e: "open-epreuves"): void;
  (e: "open-quiz"): void;
  (e: "open-reservation"): void;
}>();
</script>

<template>
  <header
    class="flex flex-col gap-2 sm:flex-row sm:items-center sm:justify-between"
  >
    <div class="min-w-0 flex items-center justify-between gap-2">
      <div class="min-w-0">
        <div class="flex items-center gap-1.5">
          <h1 class="text-sm sm:text-base font-semibold text-foreground tracking-tight truncate">
            <template v-if="isRecusSection">
              {{ $t("Mes Reçus & Solde") }}
            </template>
            <template v-else>{{ $t("Mon espace apprenant") }}</template>
          </h1>
        </div>
        <p class="hidden sm:block text-[11px] text-muted-foreground">
          {{ $t("Suivi de formation, livret REMC, reçus et leçons en temps réel.") }}
        </p>
      </div>

      <button
        type="button"
        @click="emit('open-reservation')"
        :disabled="!hasActiveCand"
        class="sm:hidden shrink-0 inline-flex h-7 items-center gap-1 rounded-full bg-brand px-2.5 text-[10.5px] font-semibold text-white transition hover:bg-brand-dark disabled:opacity-50"
      >
        <CalendarPlus class="h-3 w-3" />
        <span>{{ $t("Réserver") }}</span>
      </button>
    </div>

    <div class="flex flex-wrap items-center gap-1.5">
      <button
        type="button"
        @click="emit('open-epreuves')"
        :disabled="!hasActiveCand"
        class="hidden sm:inline-flex h-8 items-center gap-1.5 rounded-[3px] border border-brand-border bg-brand-light px-2.5 text-[11px] font-semibold text-brand-dark transition hover:bg-brand-light/80 disabled:opacity-50"
      >
        <BookOpen class="h-3.5 w-3.5 text-brand" />
        {{ $t("Épreuves") }} ({{ epreuvesCount }})
      </button>

      <button
        type="button"
        @click="emit('open-quiz')"
        :disabled="!hasActiveCand"
        class="hidden sm:inline-flex h-8 items-center gap-1.5 rounded-[3px] border border-border bg-card px-2.5 text-[11px] font-medium text-foreground transition hover:bg-muted disabled:opacity-50"
      >
        <Brain class="h-3.5 w-3.5 text-brand-dark" />
        {{ $t("Quiz") }} ({{ quizzesCount }})
      </button>

      <button
        type="button"
        @click="emit('open-reservation')"
        :disabled="!hasActiveCand"
        class="hidden sm:inline-flex h-8 items-center justify-center gap-1.5 rounded-[3px] bg-brand px-3 text-[11px] font-medium text-white transition hover:bg-brand-dark disabled:opacity-50"
      >
        <CalendarPlus class="h-3.5 w-3.5" />
        {{ $t("Réserver une leçon") }}
      </button>
    </div>
  </header>
</template>
