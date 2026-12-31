<script setup lang="ts">
import { ref, computed } from "vue";
import { useAuthStore } from "../../stores/authStore";
import { useGuichetStore } from "../../stores/guichetStore";
import { useLanguageStore } from "../../stores/languageStore";
import {
  X,
  Check,
  CheckCircle2,
  ArrowRight,
  ShieldCheck,
  CreditCard,
  MessageSquare,
  AlertTriangle,
} from "lucide-vue-next";

defineProps<{
  isOpen: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
}>();

const authStore = useAuthStore();
const guichetStore = useGuichetStore();
const languageStore = useLanguageStore();
const t = (text: string) => languageStore.t(text);
void guichetStore;

const isAnnual = ref(true);
const selectedPlanId = ref<"eleven" | "customeleven">("eleven");

// --- Analyse de la licence de l'auto-école courante ---
const school = computed(() => authStore.currentSchool);
const isLicenceExpired = computed(() => authStore.isLicenceExpired);
const daysRemaining = computed(() => authStore.trialDaysRemaining);

const rawTypeLicence = computed(() =>
  (school.value?.type_licence || "TRIAL").toUpperCase(),
);

const isTrial = computed(() => {
  const t = rawTypeLicence.value;
  return t.includes("TRIAL") || t.includes("ESSAI") || t.includes("GRATUIT");
});

const isCustomSchool = computed(() => {
  const t = rawTypeLicence.value;
  return t.includes("CUSTOM") || t.includes("SUR-MESURE");
});

// Le plan est considéré comme actif et en cours si la licence n'est pas expirée
// et qu'il reste au moins 1 jour de validité (essai 30j ou abonnement souscrit)
const isElevenProPlanActive = computed(() => {
  if (!school.value) return false;
  return !isCustomSchool.value && !isLicenceExpired.value && daysRemaining.value > 0;
});

const isCustomPlanActive = computed(() => {
  if (!school.value) return false;
  return isCustomSchool.value && !isLicenceExpired.value && daysRemaining.value > 0;
});

const expirationDateFormatted = computed(() => {
  const raw = school.value?.date_expiration_licence;
  if (!raw) return "";
  try {
    return new Date(raw).toLocaleDateString("fr-FR", {
      day: "2-digit",
      month: "long",
      year: "numeric",
    });
  } catch {
    return "";
  }
});

const daysRemainingLabel = computed(() => {
  const d = daysRemaining.value;
  if (d <= 0) return "Expiré";
  if (d === 1) return "1 jour restant";
  return `${d} jours restants`;
});

const plans = computed(() => [
  {
    id: "eleven" as const,
    name: "Eleven Pro",
    badge: "Recommandé",
    desc: "Gestion complète de votre auto-école, agences et moniteurs sans limitation.",
    priceMonthly: 12000,
    priceAnnual: 10200, // -15% en annuel
    popular: true,
    isActive: isElevenProPlanActive.value,
    isCurrentPlan: !isCustomSchool.value && Boolean(school.value),
    features: [
      "Jusqu'à 3 agences physiques incluses",
      "Candidats et dossiers illimités",
      "Application mobile PWA (moniteurs & élèves)",
      "Livret d'apprentissage numérique interactif",
      "Archivage Cloud sécurisé (photos & CNI)",
      "Flotte automobile & alertes d'entretien",
      "Paiements Mobile Money (Orange, MTN, Wave)",
      "Support WhatsApp & Téléphone 6j/7",
    ],
  },
  {
    id: "customeleven" as const,
    name: "Custom Eleven",
    badge: "Sur-Mesure",
    desc: "Déploiement dédié pour réseaux d'auto-écoles et flottes multi-régionales.",
    priceMonthly: null,
    priceAnnual: null,
    popular: false,
    isActive: isCustomPlanActive.value,
    isCurrentPlan: isCustomSchool.value && Boolean(school.value),
    features: [
      "Agences et succursales illimitées",
      "Intégration bancaire directe & terminaux sur site",
      "Hébergement dédié et souveraineté locale",
      "Formation personnalisée de vos équipes",
      "Interlocuteur technique dédié 24/7",
    ],
  },
]);

const formatPrice = (amount: number | null) => {
  if (amount === null) return "Sur devis";
  return new Intl.NumberFormat("fr-FR").format(amount) + " FCFA";
};

const handleSelectPlan = (planId: "eleven" | "customeleven", isActive: boolean) => {
  // Si le plan est encore actif, le clic est désactivé
  if (isActive) return;

  selectedPlanId.value = planId;
  const schoolName = authStore.schoolName || "Mon Auto-École";
  const planName = planId === "eleven" ? "Eleven Pro" : "Custom Eleven";
  const billingType = isAnnual.value ? "Annuelle (-15%)" : "Mensuelle";
  const msg = encodeURIComponent(
    `Bonjour ElevenDrive,\nJe souhaite souscrire / renouveler l'abonnement pour mon auto-école "${schoolName}".\nFormule : ${planName} (Facturation ${billingType}).`,
  );
  window.open(`https://wa.me/237651727932?text=${msg}`, "_blank");
};
</script>

<template>
  <div
    v-if="isOpen"
    class="fixed inset-0 z-[110] flex items-end sm:items-center justify-center bg-black/60 backdrop-blur-[2px] p-0 sm:p-4 select-none"
    @click.self="emit('close')"
  >
    <div
      class="bg-card border-t sm:border border-border rounded-t-xl sm:rounded-lg max-w-3xl w-full overflow-hidden flex flex-col max-h-[92vh] text-foreground pb-safe sm:pb-0 shadow-lg"
    >
      <!-- En-tête -->
      <div
        class="px-5 py-3.5 bg-muted/30 border-b border-border flex items-center justify-between shrink-0"
      >
        <div class="flex items-center gap-3">
          <div
            class="w-8 h-8 rounded-[4px] bg-brand/10 text-brand flex items-center justify-center border border-brand/20 shrink-0"
          >
            <ShieldCheck class="w-4 h-4" />
          </div>
          <div>
            <div class="font-bold text-foreground text-sm flex items-center gap-2 flex-wrap">
              <span>{{ t("Abonnements & Formules") }}</span>
              <span
                v-if="!isLicenceExpired && school"
                class="text-[10px] font-mono px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-700 dark:text-emerald-400 font-semibold border border-emerald-500/25 inline-flex items-center gap-1"
              >
                <CheckCircle2 class="w-3 h-3" />
                <span>{{ isTrial ? t('Essai 30j') : t('Actif') }} · {{ daysRemainingLabel }}</span>
              </span>
              <span
                v-else-if="isLicenceExpired && school"
                class="text-[10px] font-mono px-2 py-0.5 rounded bg-rose-500/10 text-rose-700 dark:text-rose-400 font-semibold border border-rose-500/25 inline-flex items-center gap-1"
              >
                <AlertTriangle class="w-3 h-3" />
                <span>{{ t("Expiré") }}</span>
              </span>
            </div>
            <p class="text-[11px] text-muted-foreground">
              {{ t("Choisissez la formule adaptée à votre établissement") }}
              <span v-if="expirationDateFormatted && !isLicenceExpired" class="font-mono">
                · {{ t("Échéance") }} : {{ expirationDateFormatted }}
              </span>
            </p>
          </div>
        </div>

        <button
          type="button"
          @click="emit('close')"
          class="p-1.5 rounded-[4px] text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
          aria-label="Fermer"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Corps -->
      <div class="p-4 sm:p-5 overflow-y-auto space-y-4 flex-1 text-xs">
        <!-- Alerte uniquement si licence expirée -->
        <div
          v-if="school && isLicenceExpired"
          class="rounded-[4px] border border-rose-500/30 bg-rose-500/10 px-3.5 py-2.5 flex items-center gap-2.5 text-rose-700 dark:text-rose-400"
        >
          <AlertTriangle class="w-4 h-4 shrink-0" />
          <div class="text-[11px]">
            <span class="font-bold">Votre période d'utilisation est arrivée à échéance.</span>
            <span class="ml-1 opacity-90">Renouvelez votre formule ci-dessous pour réactiver l'accès complet.</span>
          </div>
        </div>

        <!-- Basculeur Mensuel / Annuel -->
        <div class="flex items-center justify-center">
          <div
            class="inline-flex items-center p-0.5 rounded-[4px] bg-muted border border-border text-[11px] font-semibold"
          >
            <button
              type="button"
              @click="isAnnual = false"
              class="px-3 py-1 rounded-[3px] transition cursor-pointer"
              :class="
                !isAnnual
                  ? 'bg-card text-foreground font-bold shadow-xs'
                  : 'text-muted-foreground hover:text-foreground'
              "
            >
              {{ t("Facturation mensuelle") }}
            </button>
            <button
              type="button"
              @click="isAnnual = true"
              class="px-3 py-1 rounded-[3px] transition flex items-center gap-1.5 cursor-pointer"
              :class="
                isAnnual
                  ? 'bg-brand text-white font-bold shadow-xs'
                  : 'text-muted-foreground hover:text-foreground'
              "
            >
              <span>{{ t("Facturation annuelle") }}</span>
              <span
                class="px-1.5 py-0.2 rounded text-[9px] font-mono bg-white/20 text-white font-bold"
              >
                -15%
              </span>
            </button>
          </div>
        </div>

        <!-- Cartes de Plans -->
        <div class="grid grid-cols-1 md:grid-cols-2 gap-4 items-stretch">
          <div
            v-for="plan in plans"
            :key="plan.id"
            class="rounded-md border p-4 flex flex-col justify-between transition-colors"
            :class="[
              plan.isActive
                ? 'border-emerald-500/40 bg-muted/20'
                : plan.popular
                  ? 'border-brand/60 bg-card'
                  : 'border-border bg-card',
            ]"
          >
            <div class="space-y-3">
              <!-- Titre & badge -->
              <div>
                <div class="flex items-center justify-between gap-2">
                  <h3 class="text-sm font-bold text-foreground">
                    {{ plan.name }}
                  </h3>
                  <span
                    v-if="plan.isActive"
                    class="text-[9px] font-mono px-2 py-0.5 rounded bg-emerald-500/10 text-emerald-700 dark:text-emerald-400 font-semibold border border-emerald-500/25 uppercase"
                  >
                    Plan actuel
                  </span>
                  <span
                    v-else-if="plan.isCurrentPlan && isLicenceExpired"
                    class="text-[9px] font-mono px-2 py-0.5 rounded bg-rose-500/10 text-rose-700 dark:text-rose-400 font-semibold border border-rose-500/25 uppercase"
                  >
                    Expiré
                  </span>
                  <span
                    v-else
                    class="text-[9px] font-mono px-2 py-0.5 rounded font-semibold uppercase"
                    :class="
                      plan.popular
                        ? 'bg-brand/10 text-brand border border-brand/25'
                        : 'bg-muted text-muted-foreground border border-border'
                    "
                  >
                    {{ plan.badge }}
                  </span>
                </div>
                <p class="text-[11px] text-muted-foreground mt-1 leading-relaxed min-h-[32px]">
                  {{ plan.desc }}
                </p>
              </div>

              <!-- Tarification -->
              <div class="py-2.5 border-y border-border/60">
                <div class="flex items-baseline gap-1">
                  <span class="text-xl font-extrabold text-foreground tracking-tight">
                    {{
                      formatPrice(
                        isAnnual ? plan.priceAnnual : plan.priceMonthly,
                      )
                    }}
                  </span>
                  <span
                    v-if="plan.priceMonthly"
                    class="text-[11px] text-muted-foreground font-medium"
                  >
                    / mois
                  </span>
                </div>
                <div
                  v-if="plan.priceMonthly && isAnnual"
                  class="text-[10px] text-emerald-600 dark:text-emerald-400 font-medium mt-0.5"
                >
                  Facturé annuellement (économie de 21 600 FCFA/an)
                </div>
                <div
                  v-else-if="plan.priceMonthly"
                  class="text-[10px] text-muted-foreground mt-0.5"
                >
                  Sans engagement, renouvellement mensuel
                </div>
                <div
                  v-else
                  class="text-[10px] text-muted-foreground mt-0.5"
                >
                  Tarification adaptée au nombre d'agences
                </div>
              </div>

              <!-- Fonctionnalités incluses -->
              <div class="space-y-1.5">
                <div
                  class="text-[10px] uppercase font-bold text-muted-foreground tracking-wider"
                >
                  Inclus dans la formule :
                </div>
                <ul class="space-y-1.5">
                  <li
                    v-for="(feat, idx) in plan.features"
                    :key="idx"
                    class="flex items-start gap-2 text-[11px] text-foreground/90"
                  >
                    <Check class="w-3.5 h-3.5 text-brand shrink-0 mt-0.5" />
                    <span>{{ feat }}</span>
                  </li>
                </ul>
              </div>
            </div>

            <!-- Bouton d'action -->
            <div class="pt-3.5 mt-3.5 border-t border-border/50">
              <button
                v-if="plan.isActive"
                type="button"
                disabled
                class="w-full py-2 rounded-[4px] font-semibold text-xs flex items-center justify-center gap-1.5 bg-muted/60 text-muted-foreground border border-border cursor-not-allowed select-none"
              >
                <CheckCircle2 class="w-3.5 h-3.5 text-emerald-600 dark:text-emerald-400" />
                <span>Abonnement actif ({{ daysRemainingLabel }})</span>
              </button>

              <button
                v-else-if="plan.isCurrentPlan && isLicenceExpired"
                type="button"
                @click="handleSelectPlan(plan.id, false)"
                class="w-full py-2 rounded-[4px] font-bold text-xs transition cursor-pointer flex items-center justify-center gap-1.5 bg-brand hover:bg-brand-dark text-white"
              >
                <span>Renouveler la formule</span>
                <ArrowRight class="w-3.5 h-3.5" />
              </button>

              <button
                v-else
                type="button"
                @click="handleSelectPlan(plan.id, false)"
                class="w-full py-2 rounded-[4px] font-bold text-xs transition cursor-pointer flex items-center justify-center gap-1.5"
                :class="
                  plan.popular
                    ? 'bg-brand hover:bg-brand-dark text-white'
                    : 'bg-muted hover:bg-muted/80 text-foreground border border-border'
                "
              >
                <span>{{ plan.priceMonthly ? 'Souscrire cette formule' : 'Demander un devis' }}</span>
                <ArrowRight class="w-3.5 h-3.5" />
              </button>
            </div>
          </div>
        </div>

        <!-- Section Contact Direct & Moyens de paiement -->
        <div
          class="px-3.5 py-2.5 rounded-md bg-muted/30 border border-border flex flex-col sm:flex-row items-center justify-between gap-2.5 text-xs"
        >
          <div class="flex items-center gap-2.5">
            <CreditCard class="w-4 h-4 text-brand shrink-0" />
            <div>
              <span class="font-semibold text-foreground">Règlements acceptés :</span>
              <span class="text-[11px] text-muted-foreground ml-1">
                Orange Money, MTN MoMo, Wave, Virement & Carte bancaire
              </span>
            </div>
          </div>

          <a
            href="https://wa.me/237651727932?text=Bonjour,%20je%20souhaite%20activer%20mon%20plan%20ElevenDrive"
            target="_blank"
            rel="noopener"
            class="px-3 py-1.5 rounded-[4px] bg-emerald-600 hover:bg-emerald-700 text-white font-semibold text-[11px] flex items-center gap-1.5 transition shrink-0 cursor-pointer"
          >
            <MessageSquare class="w-3.5 h-3.5" />
            <span>Contacter sur WhatsApp</span>
          </a>
        </div>
      </div>

      <!-- Pied de modal -->
      <div
        class="px-4 py-2.5 bg-muted/30 border-t border-border flex items-center justify-between text-xs"
      >
        <span class="text-[11px] text-muted-foreground">
          Établissement : <strong class="text-foreground">{{ authStore.schoolName }}</strong>
        </span>
        <button
          type="button"
          @click="emit('close')"
          class="px-3.5 py-1.5 text-xs font-semibold rounded-[4px] bg-muted hover:bg-muted/80 text-foreground border border-border transition cursor-pointer"
        >
          Fermer
        </button>
      </div>
    </div>
  </div>
</template>
