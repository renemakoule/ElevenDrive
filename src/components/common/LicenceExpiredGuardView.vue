<script setup lang="ts">
import { ref, computed } from "vue";
import { useAuthStore } from "../../stores/authStore";
import { authBackend } from "../../services/authBackendService";
import { useGuichetStore } from "../../stores/guichetStore";
import { useLanguageStore } from "../../stores/languageStore";
import {
  Lock,
  ShieldAlert,
  Check,
  ArrowRight,
  LogOut,
  Building2,
  RefreshCw,
  Database,
  CreditCard,
} from "lucide-vue-next";

const emit = defineEmits<{
  (e: "openPricing"): void;
}>();

const authStore = useAuthStore();
const guichetStore = useGuichetStore();
const languageStore = useLanguageStore();
const t = (text: string) => languageStore.t(text);
const isChecking = ref(false);

const isDirecteur = computed(() => authStore.currentRole === "manager");
const isSuspended = computed(
  () => authStore.currentSchool?.est_actif === false,
);
const isTrial = computed(() => {
  const t = (authStore.currentSchool?.type_licence || "TRIAL").toUpperCase();
  return t.includes("TRIAL") || t.includes("ESSAI") || t.includes("GRATUIT");
});

const checkStatusNow = async () => {
  isChecking.value = true;
  try {
    const profile = await authBackend.getMyProfile();
    if (!profile) {
      guichetStore.showToast(
        "Impossible de joindre le serveur ou session expirée. Reconnectez-vous.",
        "error",
      );
      return;
    }
    await authStore.loadProfileByRole();
    if (!authStore.isLicenceExpired) {
      guichetStore.showToast("Licence actualisée et active.", "success");
    } else {
      guichetStore.showToast(
        "La licence est toujours expirée sur ce serveur.",
        "info",
      );
    }
  } finally {
    isChecking.value = false;
  }
};

const expirationDateFormatted = computed(() => {
  const raw = authStore.currentSchool?.date_expiration_licence;
  if (!raw) return "Échue";
  try {
    return new Date(raw).toLocaleDateString("fr-FR", {
      day: "2-digit",
      month: "long",
      year: "numeric",
    });
  } catch {
    return raw;
  }
});

const proFeatures = [
  "Guichet, inscriptions et caisse conformes OHADA sans interruption",
  "Planning conduite pratique, livret REMC et cours de code en visio",
  "Synchronisation cloud temps réel multi-postes et multi-agences",
  "Sauvegarde continue et support technique prioritaire",
];
</script>

<template>
  <div class="w-full h-full flex flex-col gap-4 select-none text-foreground">
    <!-- En-tête compact pleine largeur -->
    <header
      class="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3 pb-3 border-b border-border shrink-0"
    >
      <div class="flex items-start sm:items-center gap-3 min-w-0">
        <div
          class="h-9 w-9 rounded-[4px] border border-destructive/25 bg-destructive/10 text-destructive flex items-center justify-center shrink-0"
        >
          <ShieldAlert v-if="isSuspended" class="h-4 w-4" :stroke-width="1.75" />
          <Lock v-else class="h-4 w-4" :stroke-width="1.75" />
        </div>
        <div class="min-w-0">
          <div class="flex flex-wrap items-center gap-2">
            <h1 class="text-sm sm:text-base font-semibold text-foreground tracking-tight truncate">
              <template v-if="isSuspended">
                Accès suspendu — {{ authStore.schoolName }}
              </template>
              <template v-else-if="isTrial">
                Période d'essai expirée — {{ authStore.schoolName }}
              </template>
              <template v-else>
                Licence expirée — {{ authStore.schoolName }}
              </template>
            </h1>
            <span
              class="inline-flex items-center px-2 py-0.5 rounded-[3px] border border-destructive/25 bg-destructive/10 text-destructive text-[10px] font-medium"
            >
              {{ isSuspended ? "Suspendu" : "Verrouillé" }}
            </span>
          </div>
          <p class="text-xs text-muted-foreground mt-0.5">
            <template v-if="isSuspended">
              L'accès à cet établissement a été suspendu par l'administration centrale.
            </template>
            <template v-else-if="isTrial">
              L'essai gratuit de 30 jours est arrivé à échéance le {{ expirationDateFormatted }}.
            </template>
            <template v-else>
              Votre formule {{ authStore.currentSchool?.type_licence }} a expiré le {{ expirationDateFormatted }}.
            </template>
          </p>
        </div>
      </div>

      <div class="flex items-center gap-2 shrink-0">
        <button
          type="button"
          @click="checkStatusNow"
          :disabled="isChecking"
          class="inline-flex h-8 items-center gap-1.5 rounded-[3px] border border-border bg-card px-2.5 text-xs font-medium text-foreground hover:bg-muted transition cursor-pointer disabled:opacity-50"
        >
          <RefreshCw
            class="h-3.5 w-3.5 text-muted-foreground"
            :class="isChecking ? 'animate-spin' : ''"
            :stroke-width="1.75"
          />
          <span>{{ isChecking ? t("Vérification...") : t("Actualiser") }}</span>
        </button>

        <button
          type="button"
          @click="authStore.logout()"
          class="inline-flex h-8 items-center gap-1.5 rounded-[3px] border border-border bg-card px-2.5 text-xs font-medium text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
        >
          <LogOut class="h-3.5 w-3.5" :stroke-width="1.75" />
          <span>{{ t("Déconnexion") }}</span>
        </button>
      </div>
    </header>

    <!-- Grille principale structurée remplissant le contenu -->
    <div class="grid grid-cols-1 lg:grid-cols-12 gap-4 flex-1 min-h-0 items-start">
      <!-- Colonne Gauche : État du dossier & Sécurité des données -->
      <section class="lg:col-span-5 rounded-[4px] border border-border bg-card p-4 space-y-4">
        <div class="flex items-center justify-between border-b border-border pb-2.5">
          <div class="flex items-center gap-2">
            <Building2 class="h-4 w-4 text-muted-foreground" :stroke-width="1.75" />
            <h2 class="text-xs font-semibold text-foreground">
              État de l'établissement
            </h2>
          </div>
          <span class="text-[11px] font-mono text-muted-foreground">
            {{ authStore.schoolSlug }}
          </span>
        </div>

        <dl class="divide-y divide-border text-xs">
          <div class="py-2 flex items-center justify-between gap-3">
            <dt class="text-muted-foreground">Établissement</dt>
            <dd class="font-medium text-foreground text-right">{{ authStore.schoolName }}</dd>
          </div>
          <div class="py-2 flex items-center justify-between gap-3">
            <dt class="text-muted-foreground">Compte connecté</dt>
            <dd class="font-medium text-foreground text-right">
              {{ authStore.currentUser.prenom }} {{ authStore.currentUser.nom }}
            </dd>
          </div>
          <div class="py-2 flex items-center justify-between gap-3">
            <dt class="text-muted-foreground">Rôle</dt>
            <dd class="text-foreground text-right">{{ authStore.rolePermissions.roleTitle }}</dd>
          </div>
          <div class="py-2 flex items-center justify-between gap-3">
            <dt class="text-muted-foreground">Formule actuelle</dt>
            <dd class="font-mono text-foreground text-right">
              {{ authStore.currentSchool?.type_licence || "TRIAL" }}
            </dd>
          </div>
          <div class="py-2 flex items-center justify-between gap-3">
            <dt class="text-muted-foreground">Échéance</dt>
            <dd class="font-medium text-destructive text-right">{{ expirationDateFormatted }}</dd>
          </div>
        </dl>

        <div class="rounded-[3px] border border-border bg-muted/40 p-3 flex items-start gap-2.5">
          <Database class="h-4 w-4 text-brand shrink-0 mt-0.5" :stroke-width="1.75" />
          <div class="text-[11px] text-muted-foreground leading-relaxed">
            <span class="font-medium text-foreground block mb-0.5">Données préservées</span>
            Tous vos dossiers candidats, paiements et historiques restent chiffrés et sauvegardés en sécurité.
          </div>
        </div>
      </section>

      <!-- Colonne Droite : Activation Plan Pro -->
      <section class="lg:col-span-7 rounded-[4px] border border-border bg-card p-4 sm:p-5 flex flex-col justify-between gap-5">
        <div class="space-y-4">
          <div class="flex items-center justify-between border-b border-border pb-2.5">
            <div class="flex items-center gap-2">
              <CreditCard class="h-4 w-4 text-brand" :stroke-width="1.75" />
              <h2 class="text-xs font-semibold text-foreground">
                Activation & Abonnement ElevenDrive
              </h2>
            </div>
            <span class="text-[11px] font-medium text-brand">
              Plan Eleven Pro
            </span>
          </div>

          <div v-if="isDirecteur" class="space-y-3">
            <div>
              <h3 class="text-sm font-semibold text-foreground">
                Passez au plan Pro pour débloquer l'ensemble des modules
              </h3>
              <p class="text-xs text-muted-foreground mt-1 leading-relaxed">
                Le renouvellement réactive immédiatement le guichet, la caisse, les plannings et l'accès de toute votre équipe sans perte de données.
              </p>
            </div>

            <ul class="grid grid-cols-1 sm:grid-cols-2 gap-2 pt-1">
              <li
                v-for="feat in proFeatures"
                :key="feat"
                class="flex items-start gap-2 rounded-[3px] border border-border bg-background/60 p-2.5 text-[11.5px] text-foreground"
              >
                <Check class="h-3.5 w-3.5 text-brand shrink-0 mt-0.5" :stroke-width="2" />
                <span class="leading-snug">{{ feat }}</span>
              </li>
            </ul>
          </div>

          <div
            v-else
            class="rounded-[3px] border border-border bg-muted/40 p-4 space-y-1.5"
          >
            <h3 class="text-xs font-semibold text-foreground">
              Action réservée à la Direction
            </h3>
            <p class="text-xs text-muted-foreground leading-relaxed">
              L'abonnement de l'établissement est arrivé à échéance. Veuillez inviter le Directeur de l'auto-école à se connecter pour renouveler la licence.
            </p>
          </div>
        </div>

        <div
          v-if="isDirecteur"
          class="pt-3 border-t border-border flex flex-col sm:flex-row sm:items-center sm:justify-between gap-3"
        >
          <span class="text-[11px] text-muted-foreground">
            Activation immédiate après validation du forfait.
          </span>
          <button
            type="button"
            @click="emit('openPricing')"
            class="inline-flex h-9 items-center justify-center gap-2 rounded-[3px] bg-brand-dark hover:bg-brand px-4 text-xs font-semibold text-white transition cursor-pointer shrink-0"
          >
            <span>Passer au Plan Pro</span>
            <ArrowRight class="h-3.5 w-3.5" :stroke-width="2" />
          </button>
        </div>
      </section>
    </div>
  </div>
</template>
