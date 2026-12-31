<script setup lang="ts">
import { computed } from "vue";
import {
  ArrowRight,
  Wallet,
  FileText,
  BookOpen,
  Car,
  Archive,
  CalendarCheck,
  Users,
  ShieldCheck,
  Receipt,
  WifiOff,
  BarChart3,
  Bell,
} from "lucide-vue-next";
import HeroDashboardPreview from "./HeroDashboardPreview.vue";
import { useLanguageStore } from "../../stores/languageStore";

const emit = defineEmits<{
  (e: "navigate-auth"): void;
  (e: "scroll-to", id: string): void;
}>();

const languageStore = useLanguageStore();
const t = (text: string) => languageStore.t(text);

const marqueeItems = computed(() => [
  { icon: Wallet, label: t("Encaissements") },
  { icon: FileText, label: t("Dossiers candidats") },
  { icon: BookOpen, label: t("Code") },
  { icon: Car, label: t("Conduite") },
  { icon: Archive, label: t("Archivage") },
  { icon: CalendarCheck, label: t("Planning") },
  { icon: Users, label: t("Moniteurs") },
  { icon: Receipt, label: t("Reçus") },
  { icon: BarChart3, label: t("Statistiques") },
  { icon: Bell, label: t("Rappels") },
  { icon: ShieldCheck, label: t("Sécurité") },
  { icon: WifiOff, label: t("Mode hors ligne") },
]);
</script>

<template>
  <section class="relative overflow-hidden bg-background">
    <!-- Zone hero centrée avec halo multi-couleurs derrière le titre et les boutons -->
    <div class="relative mx-auto max-w-5xl px-5 pb-16 pt-20 text-center sm:px-6 sm:pb-24 sm:pt-28">
      <!-- Halo lumineux multi-couleurs centré derrière le titre et les CTA -->
      <div
        class="pointer-events-none absolute inset-0 flex items-center justify-center"
        aria-hidden="true"
        style="
          mask-image: radial-gradient(ellipse 75% 75% at 50% 50%, black 25%, transparent 100%);
          -webkit-mask-image: radial-gradient(ellipse 75% 75% at 50% 50%, black 25%, transparent 100%);
        "
      >
        <div class="relative h-[300px] w-full max-w-3xl">
          <!-- Orbe 1 : part du centre, va vers la gauche et revient au centre -->
          <div
            class="halo-orb-left absolute left-1/2 top-8 h-52 w-72 rounded-full opacity-40 dark:opacity-35 blur-[80px]"
            style="
              background: radial-gradient(
                circle at center,
                color-mix(in oklch, var(--destructive) 55%, #f59e0b 45%) 0%,
                transparent 72%
              );
            "
          />
          <!-- Orbe centre : émeraude / primaire (respiration douce) -->
          <div
            class="halo-orb-center absolute left-1/2 top-10 h-56 w-80 rounded-full opacity-35 dark:opacity-30 blur-[85px]"
            style="
              background: radial-gradient(
                circle at center,
                #10b981 0%,
                var(--brand-emerald) 55%,
                transparent 75%
              );
            "
          />
          <!-- Orbe 2 : part du centre, va vers la droite et revient au centre -->
          <div
            class="halo-orb-right absolute left-1/2 top-8 h-52 w-72 rounded-full opacity-45 dark:opacity-35 blur-[80px]"
            style="
              background: radial-gradient(
                circle at center,
                var(--brand-emerald) 0%,
                var(--primary) 50%,
                transparent 75%
              );
            "
          />
        </div>
      </div>

      <h1
        class="relative mx-auto max-w-3xl text-[36px] font-semibold leading-[1.08] tracking-[-0.03em] text-foreground sm:text-[56px] lg:text-[62px]"
      >
        <span class="block">{{ $t("Pilotez votre auto-école,") }}</span>
        <span
          class="block bg-clip-text text-transparent"
          style="
            background-image: linear-gradient(
              90deg,
              #d97706 0%,
              #10b981 48%,
              var(--brand-emerald) 100%
            );
          "
        >
          {{ $t("du guichet à la route.") }}
        </span>
      </h1>

      <p
        class="mx-auto mt-6 max-w-xl text-sm leading-relaxed text-muted-foreground sm:text-[15px]"
      >
        {{
          $t(
            "Encaissements, dossiers candidats, code, conduite et archivage réunis dans une seule plateforme, en temps réel et même sans connexion."
          )
        }}
      </p>

      <div
        class="mt-9 flex flex-col items-center justify-center gap-3 sm:flex-row"
      >
        <button
          type="button"
          class="inline-flex w-full items-center justify-center gap-2 rounded-full bg-foreground px-6 py-2.5 text-[12px] font-semibold tracking-wide text-background transition hover:opacity-90 active:scale-[0.98] shadow-[0_0_32px_-8px_var(--brand-emerald)] sm:w-auto cursor-pointer"
          @click="emit('navigate-auth')"
        >
          <span>{{ $t("Accéder à mon espace") }}</span>
          <ArrowRight class="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          class="inline-flex w-full items-center justify-center gap-1.5 rounded-full border border-border bg-card/80 backdrop-blur-xs px-5 py-2.5 text-[12px] font-medium text-foreground transition hover:bg-muted active:scale-[0.98] sm:w-auto cursor-pointer"
          @click="emit('scroll-to', 'solutions')"
        >
          {{ $t("Découvrir les solutions") }}
        </button>
      </div>
    </div>

    <!-- Marquee (sans barre horizontale au-dessus) -->
    <div class="relative">
      <div class="mx-auto max-w-6xl">
        <!-- Marquee -->
        <div
          class="marquee relative overflow-hidden py-5"
          aria-label="Fonctionnalités de la plateforme"
        >
          <div class="marquee-track flex w-max">
            <!-- Deux groupes identiques : le second est masqué aux lecteurs d'écran -->
            <div
              v-for="n in 2"
              :key="n"
              class="flex shrink-0 items-center gap-10 pr-10"
              :aria-hidden="n === 2"
            >
              <div
                v-for="item in marqueeItems"
                :key="`${n}-${item.label}`"
                class="flex shrink-0 items-center gap-2 text-muted-foreground"
              >
                <component
                  :is="item.icon"
                  class="h-4 w-4"
                  :stroke-width="1.75"
                />
                <span class="whitespace-nowrap text-[13px] font-medium">
                  {{ item.label }}
                </span>
              </div>
            </div>
          </div>

          <div
            class="pointer-events-none absolute inset-y-0 left-0 w-24 bg-gradient-to-r from-background to-transparent"
          />
          <div
            class="pointer-events-none absolute inset-y-0 right-0 w-24 bg-gradient-to-l from-background to-transparent"
          />
        </div>
      </div>
    </div>

    <!-- Second trait horizontal pleine largeur -->
    <div class="relative border-t border-border">
      <div
        class="mx-auto max-w-6xl border-x border-border px-5 pb-20 pt-12 sm:px-6 sm:pt-16"
      >
        <div class="mx-auto max-w-5xl">
          <HeroDashboardPreview />
        </div>
      </div>
    </div>
  </section>
</template>

<style scoped>
/* Couche isolée : le défilement ne dépend plus du reste de la page */
.marquee {
  contain: layout paint;
  transform: translateZ(0);
}
.marquee-track {
  animation: marquee 60s linear infinite;
  will-change: transform;
  backface-visibility: hidden;
}
.marquee:hover .marquee-track {
  animation-play-state: paused;
}
/* Chaque groupe = moitié exacte de la piste : boucle sans saut */
@keyframes marquee {
  from {
    transform: translate3d(0, 0, 0);
  }
  to {
    transform: translate3d(-50%, 0, 0);
  }
}
/* Animations réduites : on ralentit au lieu d'arrêter */
@media (prefers-reduced-motion: reduce) {
  .marquee-track {
    animation-duration: 120s;
  }
  .halo-orb-left,
  .halo-orb-right,
  .halo-orb-center {
    animation: none;
  }
}

.halo-orb-left {
  transform: translate3d(-50%, 0, 0);
  animation: halo-sweep-left 10s cubic-bezier(0.45, 0, 0.55, 1) infinite;
  will-change: transform;
}

.halo-orb-right {
  transform: translate3d(-50%, 0, 0);
  animation: halo-sweep-right 10s cubic-bezier(0.45, 0, 0.55, 1) infinite;
  will-change: transform;
}

.halo-orb-center {
  transform: translate3d(-50%, 0, 0);
  animation: halo-breathe 10s cubic-bezier(0.45, 0, 0.55, 1) infinite;
  will-change: transform;
}

@keyframes halo-sweep-left {
  0%,
  100% {
    transform: translate3d(-50%, 0, 0) scale(1);
  }
  50% {
    transform: translate3d(calc(-50% - 140px), -8px, 0) scale(1.06);
  }
}

@keyframes halo-sweep-right {
  0%,
  100% {
    transform: translate3d(-50%, 0, 0) scale(1);
  }
  50% {
    transform: translate3d(calc(-50% + 140px), 8px, 0) scale(1.06);
  }
}

@keyframes halo-breathe {
  0%,
  100% {
    transform: translate3d(-50%, 0, 0) scale(1);
  }
  50% {
    transform: translate3d(-50%, 0, 0) scale(1.05);
  }
}
</style>
