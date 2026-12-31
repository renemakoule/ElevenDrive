<script setup lang="ts">
import {
  LayoutList,
  CalendarRange,
  ChevronLeft,
  ChevronRight,
  Calendar,
  Search,
  CheckCircle2,
  Clock,
  Car,
  Brain,
} from "lucide-vue-next";

defineProps<{
  viewMode: "jour" | "semaine";
  searchQuery?: string;
  selectedDate: string;
  todayIso: string;
  dateLongue: string;
  weekDays: Array<{
    date: string;
    dayName: string;
    dayNumber: number;
    isToday: boolean;
    isSelected: boolean;
    count: number;
  }>;
  stats: Array<{
    key: string;
    featured?: boolean;
    label: string;
    value: string;
    tag?: string;
    progress?: number;
    caption: string;
  }>;
}>();

const emit = defineEmits<{
  "update:viewMode": [mode: "jour" | "semaine"];
  "update:searchQuery": [query: string];
  prevDay: [];
  nextDay: [];
  resetToday: [];
  selectDate: [iso: string];
}>();

const iconForKey = (key: string) => {
  if (key === "emargement") return CheckCircle2;
  if (key === "heures") return Clock;
  if (key === "vehicule") return Car;
  return Brain;
};
</script>

<template>
  <div class="space-y-4">
    <!-- ═════════ BARRE DE RECHERCHE COMPACTE (style Image 2) ═════════ -->
    <div class="relative">
      <Search
        class="pointer-events-none absolute left-3 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-muted-foreground"
      />
      <input
        :value="searchQuery || ''"
        @input="emit('update:searchQuery', ($event.target as HTMLInputElement).value)"
        type="text"
        :placeholder="$t('Rechercher un élève, un horaire ou une formule...')"
        class="h-9 w-full rounded-xl sm:rounded-[4px] border border-border/70 bg-muted/40 pl-8 pr-3 text-xs text-foreground placeholder:text-muted-foreground focus:border-brand focus:bg-card focus:outline-none transition"
      />
    </div>

    <!-- ═════════ GRILLE 2x2 COMPACTE KPIs (style exact Image 2) ═════════ -->
    <section class="grid grid-cols-2 gap-2.5 lg:grid-cols-4">
      <div
        v-for="s in stats"
        :key="s.key"
        class="rounded-xl sm:rounded-[4px] border p-3 transition"
        :class="
          s.featured
            ? 'bg-brand text-white border-brand'
            : 'bg-card text-foreground border-border'
        "
      >
        <div class="flex items-center justify-between gap-1">
          <span
            class="text-[10px] font-medium truncate"
            :class="s.featured ? 'text-white/80' : 'text-muted-foreground'"
          >
            {{ s.tag || s.label }}
          </span>
        </div>

        <div class="mt-2 flex items-center gap-2">
          <div
            class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg"
            :class="
              s.featured
                ? 'bg-white/15 text-white'
                : 'bg-muted text-brand'
            "
          >
            <component :is="iconForKey(s.key)" class="h-3.5 w-3.5" :stroke-width="1.9" />
          </div>
          <div class="min-w-0">
            <div class="truncate text-xs font-semibold leading-tight">
              {{ s.label }}
            </div>
            <div
              class="truncate text-[10.5px] font-bold tabular-nums leading-tight mt-0.5"
              :class="s.featured ? 'text-white/95' : 'text-foreground'"
            >
              {{ s.value }}
            </div>
          </div>
        </div>

        <div v-if="s.progress !== undefined" class="mt-2.5 space-y-1">
          <div class="flex items-center justify-between text-[9.5px]">
            <span
              class="truncate"
              :class="s.featured ? 'text-white/75' : 'text-muted-foreground'"
            >
              {{ s.caption }}
            </span>
            <span class="font-semibold tabular-nums shrink-0 ml-1">
              {{ s.progress }}%
            </span>
          </div>
          <div
            class="h-1 w-full overflow-hidden rounded-full"
            :class="s.featured ? 'bg-white/25' : 'bg-muted'"
            role="progressbar"
            :aria-valuenow="s.progress"
            aria-valuemin="0"
            aria-valuemax="100"
            :aria-label="s.label"
          >
            <div
              class="h-full rounded-full transition-all duration-300"
              :class="s.featured ? 'bg-white' : 'bg-brand'"
              :style="{ width: s.progress + '%' }"
            />
          </div>
        </div>
      </div>
    </section>

    <!-- ═════════ BARRE DE NAVIGATION TEMPORELLE & CALENDRIER ═════════ -->
    <div class="space-y-2.5 rounded-xl sm:rounded-[4px] border border-border/70 sm:border-border bg-card p-3">
      <!-- Ligne 1 : Commandes principales et Commutateur Jour / Semaine -->
      <div class="flex flex-wrap items-center justify-between gap-2">
        <!-- Sélecteur de mode d'affichage -->
        <div
          class="inline-flex rounded-full sm:rounded-[4px] border border-border/70 sm:border-border bg-muted/50 p-0.5"
        >
          <button
            type="button"
            @click="emit('update:viewMode', 'jour')"
            class="inline-flex items-center gap-1.5 rounded-full sm:rounded-[4px] px-2.5 sm:px-3 py-1 text-[11px] sm:text-xs font-medium transition"
            :class="
              viewMode === 'jour'
                ? 'bg-background text-foreground font-semibold'
                : 'text-muted-foreground hover:text-foreground'
            "
          >
            <LayoutList class="h-3 w-3 sm:h-3.5 sm:w-3.5" />
            <span>{{ $t("Journée") }}</span>
          </button>
          <button
            type="button"
            @click="emit('update:viewMode', 'semaine')"
            class="inline-flex items-center gap-1.5 rounded-full sm:rounded-[4px] px-2.5 sm:px-3 py-1 text-[11px] sm:text-xs font-medium transition"
            :class="
              viewMode === 'semaine'
                ? 'bg-background text-foreground font-semibold'
                : 'text-muted-foreground hover:text-foreground'
            "
          >
            <CalendarRange class="h-3 w-3 sm:h-3.5 sm:w-3.5" />
            <span>{{ $t("Semaine") }}</span>
          </button>
        </div>

        <!-- Contrôles de dates : Précédent, Suivant, Aujourd'hui, Input Date -->
        <div class="flex items-center gap-1.5 text-xs">
          <button
            type="button"
            @click="emit('prevDay')"
            :title="$t('Jour précédent')"
            class="inline-flex h-7 w-7 sm:h-8 sm:w-8 items-center justify-center rounded-full sm:rounded-[4px] border border-border/70 sm:border-border bg-background text-foreground hover:bg-muted transition"
          >
            <ChevronLeft class="h-3.5 w-3.5 sm:h-4 sm:w-4" />
          </button>

          <button
            v-if="selectedDate !== todayIso"
            type="button"
            @click="emit('resetToday')"
            class="inline-flex h-8 items-center gap-1 rounded-[4px] border border-brand-border bg-brand-light px-2.5 text-xs font-semibold text-brand-dark hover:bg-brand-light/80 transition"
          >
            {{ $t("Aujourd'hui") }}
          </button>

          <!-- Input Date natif déguisé pour choisir n'importe quel jour -->
          <label
            class="relative inline-flex h-8 items-center gap-1.5 rounded-[4px] border border-border bg-background px-2.5 font-medium text-foreground hover:bg-muted cursor-pointer transition"
          >
            <Calendar class="h-3.5 w-3.5 text-brand" />
            <span class="capitalize text-xs">{{ dateLongue }}</span>
            <input
              type="date"
              :value="selectedDate"
              @change="
                (e) => emit('selectDate', (e.target as HTMLInputElement).value)
              "
              class="absolute inset-0 opacity-0 cursor-pointer w-full h-full"
            />
          </label>

          <button
            type="button"
            @click="emit('nextDay')"
            :title="$t('Jour suivant')"
            class="inline-flex h-8 w-8 items-center justify-center rounded-[4px] border border-border bg-background text-foreground hover:bg-muted transition"
          >
            <ChevronRight class="h-4 w-4" />
          </button>
        </div>
      </div>

      <!-- Ligne 2 : Carrousel des 7 jours de la semaine (Pills interactives) -->
      <div class="grid grid-cols-7 gap-1.5 pt-1 border-t border-border/50">
        <button
          v-for="d in weekDays"
          :key="d.date"
          type="button"
          @click="emit('selectDate', d.date)"
          class="relative flex flex-col items-center justify-center rounded-[4px] py-2 px-1 text-center transition select-none"
          :class="[
            d.isSelected
              ? 'bg-brand text-white ring-2 ring-brand/40'
              : 'border border-border/70 bg-muted/20 hover:bg-muted hover:border-foreground/20 text-foreground',
          ]"
        >
          <!-- Badge Aujourd'hui -->
          <span
            v-if="d.isToday && !d.isSelected"
            class="absolute -top-1 rounded-full bg-brand px-1 text-[8px] font-bold text-white uppercase"
          >
            {{ $t("Auj.") }}
          </span>

          <span
            class="text-[10px] font-semibold tracking-wider uppercase"
            :class="d.isSelected ? 'text-white/90' : 'text-muted-foreground'"
          >
            {{ d.dayName }}
          </span>

          <span
            class="text-sm font-bold tabular-nums mt-0.5"
            :class="d.isSelected ? 'text-white' : 'text-foreground'"
          >
            {{ d.dayNumber }}
          </span>

          <!-- Indicateur de séances -->
          <span
            v-if="d.count > 0"
            class="mt-1 h-1.5 w-1.5 rounded-full"
            :class="d.isSelected ? 'bg-white' : 'bg-brand'"
          ></span>
          <span
            v-else
            class="mt-1 h-1.5 w-1.5 rounded-full bg-transparent"
          ></span>
        </button>
      </div>
    </div>
  </div>
</template>
