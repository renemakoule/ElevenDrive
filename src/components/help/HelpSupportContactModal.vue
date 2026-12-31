<script setup lang="ts">
import { ref, watch, onUnmounted } from "vue";
import { useLanguageStore } from "../../stores/languageStore";
import { useAuthStore } from "../../stores/authStore";
import { supportService } from "../../services/supportService";
import { nativeNotificationEngine } from "../../services/nativeNotificationService";
import type { SupportTicket } from "../../types";
import {
  Phone,
  MessageSquare,
  X,
  Send,
  CheckCircle2,
  Clock,
  ShieldCheck,
  AlertCircle,
  Printer,
  Wifi,
  Loader2,
  RefreshCw,
  LifeBuoy,
  Pencil,
  Trash2,
} from "lucide-vue-next";

const props = defineProps<{
  isOpen: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
}>();

const languageStore = useLanguageStore();
const authStore = useAuthStore();
const t = (text: string) => languageStore.t(text);

const activeView = ref<"new" | "tracking">("new");
const isSent = ref(false);
const isSubmitting = ref(false);
const errorMessage = ref<string | null>(null);
const myTickets = ref<SupportTicket[]>([]);
const isLoadingTickets = ref(false);
const editingTicketId = ref<string | null>(null);
const editTicketForm = ref({ sujet: "", priorite: "normale", message: "" });
const confirmDeleteTicketId = ref<string | null>(null);
const isTicketMutating = ref(false);
let unsubscribeWs: (() => void) | null = null;

const startEditTicket = (tk: SupportTicket) => {
  editingTicketId.value = tk.id;
  confirmDeleteTicketId.value = null;
  editTicketForm.value = {
    sujet: tk.sujet,
    priorite: tk.priorite || "normale",
    message: tk.message,
  };
};

const cancelEditTicket = () => {
  editingTicketId.value = null;
};

const saveEditTicket = async (ticketId: string) => {
  if (!editTicketForm.value.message.trim() || isTicketMutating.value) return;
  isTicketMutating.value = true;
  try {
    const updated = await supportService.updateTicket(ticketId, {
      sujet: editTicketForm.value.sujet,
      priorite: editTicketForm.value.priorite,
      message: editTicketForm.value.message.trim(),
    });
    const idx = myTickets.value.findIndex((t) => t.id === ticketId);
    if (idx !== -1) myTickets.value[idx] = updated;
    editingTicketId.value = null;
  } catch (err: any) {
    errorMessage.value = err?.message || t("Échec de la modification");
  } finally {
    isTicketMutating.value = false;
  }
};

const deleteMyTicket = async (ticketId: string) => {
  if (isTicketMutating.value) return;
  isTicketMutating.value = true;
  try {
    await supportService.deleteTicket(ticketId);
    myTickets.value = myTickets.value.filter((t) => t.id !== ticketId);
    confirmDeleteTicketId.value = null;
  } catch (err: any) {
    errorMessage.value = err?.message || t("Échec de la suppression");
  } finally {
    isTicketMutating.value = false;
  }
};

const loadMyTickets = async () => {
  if (!authStore.currentUser?.auto_ecole_id) return;
  isLoadingTickets.value = true;
  try {
    myTickets.value = await supportService.getSchoolTickets();
  } catch {
    // Silencieux si hors ligne
  } finally {
    isLoadingTickets.value = false;
  }
};

watch(
  () => props.isOpen,
  (open) => {
    if (open) {
      loadMyTickets();
      if (!unsubscribeWs) {
        unsubscribeWs = nativeNotificationEngine.subscribe((event) => {
          if (
            event.type === "NOTIFICATION_NEW" &&
            event.data?.module === "support"
          ) {
            loadMyTickets();
          }
        });
      }
    } else if (unsubscribeWs) {
      unsubscribeWs();
      unsubscribeWs = null;
    }
  },
);

onUnmounted(() => {
  if (unsubscribeWs) {
    unsubscribeWs();
    unsubscribeWs = null;
  }
});

const sujetLabels: Record<string, string> = {
  probleme_technique: "Panne logicielle / Bug",
  imprimante: "Imprimante thermique / Ticket ESC/POS",
  synchronisation: "Synchronisation Neon Cloud / Réseau",
  pedagogie: "Question réglementation / Tarifs",
  autre: "Autre demande",
};

const ticketStatusBadge = (statut: string) => {
  switch (statut) {
    case "resolu":
      return {
        label: t("Résolu"),
        cls: "bg-emerald-500/10 text-emerald-700 dark:text-emerald-400 border-emerald-500/25",
      };
    case "en_cours":
      return {
        label: t("En cours"),
        cls: "bg-amber-500/10 text-amber-700 dark:text-amber-400 border-amber-500/25",
      };
    default:
      return {
        label: t("Ouvert"),
        cls: "bg-rose-500/10 text-rose-700 dark:text-rose-400 border-rose-500/25",
      };
  }
};

const form = ref({
  nom: authStore.currentUser
    ? `${authStore.currentUser.prenom || ""} ${authStore.currentUser.nom || ""}`.trim()
    : "",
  email: authStore.currentUser?.email || "",
  sujet: "probleme_technique",
  priorite: "normale",
  message: "",
});

const envoyerDemande = async () => {
  if (!form.value.message.trim()) return;

  isSubmitting.value = true;
  errorMessage.value = null;

  try {
    await supportService.createTicket({
      auto_ecole_id: authStore.currentUser?.auto_ecole_id || undefined,
      nom: form.value.nom.trim() || "Utilisateur ElevenDrive",
      email: form.value.email.trim() || "contact@autoschool.local",
      sujet: form.value.sujet,
      priorite: form.value.priorite,
      message: form.value.message.trim(),
    });
    isSent.value = true;
    await loadMyTickets();
  } catch (err: any) {
    errorMessage.value = err.message || t("Échec de la transmission du ticket");
  } finally {
    isSubmitting.value = false;
  }
};

const reinitialiser = () => {
  isSent.value = false;
  form.value.message = "";
  errorMessage.value = null;
};
</script>

<template>
  <div
    v-if="isOpen"
    class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 backdrop-blur-xs p-4 select-none animate-in fade-in duration-150"
    @click.self="emit('close')"
  >
    <div
      class="bg-card border border-border rounded-[3px] max-w-xl w-full overflow-hidden flex flex-col max-h-[90vh]"
    >
      <!-- En-tête -->
      <div
        class="p-4 bg-muted/40 border-b border-border flex items-center justify-between shrink-0"
      >
        <div class="flex items-center space-x-2.5">
          <div
            class="w-8 h-8 rounded-[4px] bg-brand-light text-brand-dark flex items-center justify-center font-bold"
          >
            <Phone class="w-4 h-4 text-brand" />
          </div>
          <div>
            <div
              class="font-bold text-foreground text-sm flex items-center gap-2"
            >
              <span>{{ t("Contacter l'Équipe Support") }}</span>
              <span
                class="text-[10px] px-1.5 py-0.2 rounded bg-emerald-500/10 text-emerald-600 dark:text-emerald-400 font-medium border border-emerald-500/20"
              >
                {{ t("Support 7j/7") }}
              </span>
            </div>
            <div class="text-[11px] text-muted-foreground">
              {{
                t(
                  "Une question, un blocage ou une urgence matérielle ? Nous intervenons sans délai.",
                )
              }}
            </div>
          </div>
        </div>
        <button
          type="button"
          @click="emit('close')"
          class="p-1 rounded-[4px] text-muted-foreground hover:text-foreground hover:bg-muted transition"
          :title="t('Fermer')"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Corps du formulaire / Canaux directs -->
      <div class="p-4 overflow-y-auto space-y-4 flex-1 min-h-0 text-xs">
        <!-- Canaux Rapides WhatsApp & Téléphone -->
        <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
          <!-- WhatsApp -->
          <a
            href="https://wa.me/237651727932?text=Bonjour%20Support%20ElevenDrive,%20j'ai%20besoin%20d'aide."
            target="_blank"
            class="p-3 rounded-[4px] bg-emerald-500/10 border border-emerald-500/30 hover:bg-emerald-500/20 text-emerald-800 dark:text-emerald-300 transition flex items-center space-x-3 group"
          >
            <div
              class="w-9 h-9 rounded-[4px] bg-emerald-600 text-white flex items-center justify-center shrink-0"
            >
              <MessageSquare class="w-5 h-5" />
            </div>
            <div class="min-w-0">
              <div
                class="font-bold text-xs text-foreground group-hover:text-emerald-600"
              >
                {{ t("WhatsApp Support") }}
              </div>
              <div class="text-[10px] text-muted-foreground truncate">
                {{ t("Réponse en moins de 10 min") }}
              </div>
            </div>
          </a>

          <!-- Hotline Téléphone -->
          <a
            href="tel:+237651727932"
            class="p-3 rounded-[4px] bg-blue-500/10 border border-blue-500/30 hover:bg-blue-500/20 text-blue-800 dark:text-blue-300 transition flex items-center space-x-3 group"
          >
            <div
              class="w-9 h-9 rounded-[4px] bg-blue-600 text-white flex items-center justify-center shrink-0 shadow-xs"
            >
              <Phone class="w-5 h-5" />
            </div>
            <div class="min-w-0">
              <div
                class="font-bold text-xs text-foreground group-hover:text-blue-600"
              >
                {{ t("Hotline Téléphonique") }}
              </div>
              <div class="text-[10px] text-muted-foreground truncate">
                {{ t("+237 651 72 79 32 (8h - 19h)") }}
              </div>
            </div>
          </a>
        </div>

        <!-- Onglets : Nouveau Ticket / Suivi de mes tickets -->
        <div
          v-if="authStore.currentUser?.auto_ecole_id"
          class="flex items-center justify-between gap-2 border-b border-border pb-2.5"
        >
          <div
            class="inline-flex items-center p-0.5 rounded-[4px] bg-muted border border-border text-[11px] font-medium"
          >
            <button
              type="button"
              @click="activeView = 'new'"
              class="px-3 py-1 rounded-[3px] transition cursor-pointer"
              :class="
                activeView === 'new'
                  ? 'bg-card text-foreground font-semibold shadow-2xs'
                  : 'text-muted-foreground hover:text-foreground'
              "
            >
              {{ t("Nouveau ticket") }}
            </button>
            <button
              type="button"
              @click="activeView = 'tracking'; loadMyTickets()"
              class="px-3 py-1 rounded-[3px] transition cursor-pointer inline-flex items-center gap-1.5"
              :class="
                activeView === 'tracking'
                  ? 'bg-card text-foreground font-semibold shadow-2xs'
                  : 'text-muted-foreground hover:text-foreground'
              "
            >
              <span>{{ t("Suivi de mes tickets") }}</span>
              <span
                v-if="myTickets.length > 0"
                class="px-1.5 py-0.2 rounded bg-brand/10 text-brand font-mono text-[10px] font-bold"
              >
                {{ myTickets.length }}
              </span>
            </button>
          </div>

          <button
            v-if="activeView === 'tracking'"
            type="button"
            @click="loadMyTickets"
            :disabled="isLoadingTickets"
            class="inline-flex items-center gap-1 px-2 py-1 rounded-[4px] border border-border bg-card text-[11px] text-muted-foreground hover:text-foreground transition cursor-pointer"
          >
            <RefreshCw class="w-3 h-3" :class="{ 'animate-spin': isLoadingTickets }" />
            <span>{{ t("Actualiser") }}</span>
          </button>
        </div>

        <!-- Vue Suivi de mes tickets -->
        <div v-if="activeView === 'tracking'" class="space-y-2.5">
          <div
            v-if="isLoadingTickets && myTickets.length === 0"
            class="py-8 text-center text-muted-foreground text-xs"
          >
            {{ t("Chargement de vos tickets...") }}
          </div>

          <div
            v-else-if="myTickets.length === 0"
            class="py-8 text-center border border-dashed border-border rounded-[4px] bg-muted/20 space-y-2"
          >
            <LifeBuoy class="w-7 h-7 text-muted-foreground/50 mx-auto" />
            <div class="font-semibold text-foreground text-xs">
              {{ t("Aucun ticket soumis pour le moment") }}
            </div>
            <p class="text-[11px] text-muted-foreground">
              {{ t("Vos demandes d'intervention et les réponses du support apparaîtront ici.") }}
            </p>
          </div>

          <div v-else class="space-y-2.5">
            <div
              v-for="tk in myTickets"
              :key="tk.id"
              class="rounded-[4px] border border-border bg-card p-3 space-y-2"
            >
              <div class="flex items-start justify-between gap-2">
                <div class="min-w-0">
                  <div class="flex items-center gap-2 flex-wrap">
                    <span
                      class="px-1.5 py-0.5 rounded-[3px] border text-[10px] font-semibold uppercase"
                      :class="ticketStatusBadge(tk.statut).cls"
                    >
                      {{ ticketStatusBadge(tk.statut).label }}
                    </span>
                    <span class="font-bold text-foreground text-xs truncate">
                      {{ t(sujetLabels[tk.sujet] || tk.sujet) }}
                    </span>
                  </div>
                  <div class="text-[10px] font-mono text-muted-foreground mt-0.5">
                    #{{ tk.id.slice(0, 8) }} · {{ new Date(tk.created_at).toLocaleString("fr-FR") }}
                  </div>
                </div>
                <div class="flex items-center gap-1.5 shrink-0">
                  <span class="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-muted text-muted-foreground border border-border">
                    {{ tk.priorite }}
                  </span>
                  <button
                    v-if="tk.statut !== 'resolu' && editingTicketId !== tk.id"
                    type="button"
                    @click="startEditTicket(tk)"
                    class="p-1 rounded-[3px] border border-border bg-card text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
                    :title="t('Modifier')"
                  >
                    <Pencil class="w-3 h-3" />
                  </button>
                  <button
                    v-if="confirmDeleteTicketId !== tk.id"
                    type="button"
                    @click="confirmDeleteTicketId = tk.id"
                    class="p-1 rounded-[3px] border border-border bg-card text-muted-foreground hover:text-rose-600 hover:border-rose-500/40 transition cursor-pointer"
                    :title="t('Supprimer')"
                  >
                    <Trash2 class="w-3 h-3" />
                  </button>
                </div>
              </div>

              <!-- Confirmation suppression -->
              <div
                v-if="confirmDeleteTicketId === tk.id"
                class="flex items-center justify-between gap-2 p-2 rounded-[3px] border border-rose-500/30 bg-rose-500/10 text-[11px]"
              >
                <span class="text-rose-700 dark:text-rose-400 font-medium">
                  {{ t("Supprimer définitivement ce ticket ?") }}
                </span>
                <div class="flex items-center gap-1.5 shrink-0">
                  <button
                    type="button"
                    @click="confirmDeleteTicketId = null"
                    class="px-2 py-0.5 rounded-[3px] border border-border bg-card text-foreground hover:bg-muted transition cursor-pointer"
                  >
                    {{ t("Annuler") }}
                  </button>
                  <button
                    type="button"
                    :disabled="isTicketMutating"
                    @click="deleteMyTicket(tk.id)"
                    class="px-2 py-0.5 rounded-[3px] bg-rose-600 hover:bg-rose-700 text-white font-semibold transition cursor-pointer disabled:opacity-50"
                  >
                    {{ t("Supprimer") }}
                  </button>
                </div>
              </div>

              <!-- Mode édition inline -->
              <div v-if="editingTicketId === tk.id" class="space-y-2 p-2.5 rounded-[3px] border border-brand/30 bg-muted/20">
                <div class="grid grid-cols-2 gap-2">
                  <select
                    v-model="editTicketForm.sujet"
                    class="w-full text-[11px] p-1.5 rounded-[4px] border border-border bg-background"
                  >
                    <option value="probleme_technique">{{ t("Panne logicielle / Bug") }}</option>
                    <option value="imprimante">{{ t("Imprimante & Reçus de caisse") }}</option>
                    <option value="synchronisation">{{ t("Synchronisation & Réseau") }}</option>
                    <option value="pedagogie">{{ t("Question réglementation / Tarifs") }}</option>
                    <option value="autre">{{ t("Autre demande") }}</option>
                  </select>
                  <select
                    v-model="editTicketForm.priorite"
                    class="w-full text-[11px] p-1.5 rounded-[4px] border border-border bg-background"
                  >
                    <option value="normale">{{ t("Normale") }}</option>
                    <option value="urgente">{{ t("Urgente") }}</option>
                    <option value="bloquante">{{ t("Bloquante") }}</option>
                  </select>
                </div>
                <textarea
                  v-model="editTicketForm.message"
                  rows="3"
                  class="w-full p-2 text-[11px] rounded-[4px] border border-border bg-background focus:outline-hidden focus:ring-1 focus:ring-brand"
                ></textarea>
                <div class="flex items-center justify-end gap-1.5">
                  <button
                    type="button"
                    @click="cancelEditTicket"
                    class="px-2.5 py-1 rounded-[3px] border border-border bg-card text-[11px] text-foreground hover:bg-muted transition cursor-pointer"
                  >
                    {{ t("Annuler") }}
                  </button>
                  <button
                    type="button"
                    :disabled="isTicketMutating || !editTicketForm.message.trim()"
                    @click="saveEditTicket(tk.id)"
                    class="px-2.5 py-1 rounded-[3px] bg-brand hover:bg-brand-dark text-white text-[11px] font-semibold transition cursor-pointer disabled:opacity-50"
                  >
                    {{ t("Enregistrer") }}
                  </button>
                </div>
              </div>

              <p v-else class="text-[11px] text-foreground/90 whitespace-pre-wrap bg-muted/30 p-2 rounded-[3px] border border-border/60">
                {{ languageStore.translateDynamic(tk.message) }}
              </p>

              <div
                v-if="tk.reponse_admin"
                class="rounded-[3px] border border-brand/25 bg-brand/5 p-2.5 space-y-1"
              >
                <div class="flex items-center justify-between text-[10px] font-semibold text-brand">
                  <span>{{ tk.repondu_par || t("Support ElevenDrive") }}</span>
                  <span v-if="tk.date_reponse" class="font-mono text-muted-foreground font-normal">
                    {{ new Date(tk.date_reponse).toLocaleString("fr-FR") }}
                  </span>
                </div>
                <p class="text-[11px] text-foreground whitespace-pre-wrap">
                  {{ languageStore.translateDynamic(tk.reponse_admin) }}
                </p>
              </div>
            </div>
          </div>
        </div>

        <!-- Vue Nouveau Ticket -->
        <template v-else>
        <!-- Formulaire de Ticket Écrit -->
        <div
          class="border border-border rounded-[3px] p-4 bg-muted/20 space-y-3"
        >
          <div
            class="flex items-center justify-between border-b border-border/50 pb-2"
          >
            <span class="font-bold text-foreground text-xs">
              {{ t("Ouvrir un Ticket d'Intervention") }}
            </span>
            <span
              class="text-[10px] text-muted-foreground flex items-center gap-1"
            >
              <Clock class="w-3 h-3 text-muted-foreground" />
              <span>{{ t("Traitement prioritaire") }}</span>
            </span>
          </div>

          <div v-if="isSent" class="py-6 text-center space-y-2">
            <CheckCircle2 class="w-10 h-10 text-emerald-500 mx-auto" />
            <div class="font-bold text-foreground text-sm">
              {{ t("Ticket transmis avec succès !") }}
            </div>
            <p class="text-[11px] text-muted-foreground max-w-sm mx-auto">
              {{
                t(
                  "Notre équipe technique a reçu votre signalement et prend contact avec votre établissement dans les plus brefs délais.",
                )
              }}
            </p>
            <button
              type="button"
              @click="reinitialiser"
              class="mt-2 px-3 py-1.5 rounded-[4px] bg-muted text-foreground hover:bg-muted/80 text-xs font-medium transition"
            >
              {{ t("Envoyer un autre message") }}
            </button>
          </div>

          <form v-else @submit.prevent="envoyerDemande" class="space-y-3">
            <div class="grid grid-cols-2 gap-3">
              <div>
                <label
                  class="block text-[11px] font-medium text-muted-foreground mb-1"
                >
                  {{ t("Type d'intervention") }}
                </label>
                <select
                  v-model="form.sujet"
                  class="w-full text-xs p-2 rounded-[4px] border border-border bg-background"
                >
                  <option value="probleme_technique">
                    {{ t("Panne logicielle / Bug") }}
                  </option>
                  <option value="imprimante">
                    {{ t("Imprimante & Reçus de caisse") }}
                  </option>
                  <option value="synchronisation">
                    {{ t("Synchronisation & Réseau") }}
                  </option>
                  <option value="pedagogie">
                    {{ t("Question réglementation / Tarifs") }}
                  </option>
                  <option value="autre">{{ t("Autre demande") }}</option>
                </select>
              </div>

              <div>
                <label
                  class="block text-[11px] font-medium text-muted-foreground mb-1"
                >
                  {{ t("Degré d'urgence") }}
                </label>
                <select
                  v-model="form.priorite"
                  class="w-full text-xs p-2 rounded-[4px] border border-border bg-background"
                >
                  <option value="normale">
                    {{ t("Normale (dans la journée)") }}
                  </option>
                  <option value="urgente">
                    {{ t("Urgente (dans l'heure)") }}
                  </option>
                  <option value="bloquante">
                    {{ t("Bloquante (Guichet arrêté)") }}
                  </option>
                </select>
              </div>
            </div>

            <div>
              <label
                class="block text-[11px] font-medium text-muted-foreground mb-1"
              >
                {{ t("Description détaillée du problème") }}
              </label>
              <textarea
                v-model="form.message"
                rows="3"
                required
                :placeholder="
                  t(
                    'Décrivez la situation, le numéro de reçu ou le problème rencontré...',
                  )
                "
                class="w-full p-2.5 text-xs rounded-[4px] border border-border bg-background focus:outline-hidden focus:ring-1 focus:ring-brand"
              ></textarea>
            </div>

            <!-- Alerte erreur éventuelle -->
            <div
              v-if="errorMessage"
              class="p-2.5 rounded-[4px] bg-rose-500/10 border border-rose-500/20 text-rose-600 dark:text-rose-400 text-xs flex items-center gap-2"
            >
              <AlertCircle class="w-4 h-4 shrink-0" />
              <span>{{ errorMessage }}</span>
            </div>

            <div class="flex items-center justify-between pt-1">
              <span
                class="text-[10px] text-muted-foreground flex items-center gap-1"
              >
                <ShieldCheck class="w-3.5 h-3.5 text-emerald-500" />
                <span>{{ t("Transmission sécurisée") }}</span>
              </span>
              <button
                type="submit"
                :disabled="isSubmitting"
                class="inline-flex items-center gap-1.5 px-4 py-2 rounded-[4px] bg-brand hover:bg-brand-dark text-white font-semibold text-xs shadow-xs transition active:scale-95 cursor-pointer disabled:opacity-50"
              >
                <Loader2 v-if="isSubmitting" class="w-3.5 h-3.5 animate-spin" />
                <Send v-else class="w-3.5 h-3.5" />
                <span>{{
                  isSubmitting
                    ? t("Envoi en cours...")
                    : t("Transmettre au Support")
                }}</span>
              </button>
            </div>
          </form>
        </div>

        <!-- État de connexion -->
        <div
          class="p-2.5 rounded-[4px] bg-muted/40 border border-border/70 flex items-center justify-between text-[11px]"
        >
          <div class="flex items-center space-x-2 text-muted-foreground">
            <Wifi class="w-3.5 h-3.5 text-emerald-500" />
            <span>{{
              t("Serveur Cloud : Opérationnel")
            }}</span>
          </div>
          <div class="flex items-center space-x-2 text-muted-foreground">
            <Printer class="w-3.5 h-3.5 text-brand" />
            <span>{{ t("Imprimante reçus : Prête") }}</span>
          </div>
        </div>
        </template>
      </div>

      <!-- Pied de page -->
      <div
        class="p-3 bg-muted/40 border-t border-border flex items-center justify-between text-xs text-muted-foreground shrink-0"
      >
        <span class="text-[11px]">
          {{ t("Email : support@elevendrive.com") }}
        </span>
        <button
          type="button"
          @click="emit('close')"
          class="px-3 py-1.5 rounded-[4px] bg-muted hover:bg-muted/80 text-foreground font-medium text-xs transition"
        >
          {{ t("Fermer") }}
        </button>
      </div>
    </div>
  </div>
</template>
