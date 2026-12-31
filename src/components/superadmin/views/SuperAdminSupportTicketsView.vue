<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { superAdminApi } from "../../../services/superAdminService";
import { useGuichetStore } from "../../../stores/guichetStore";
import { useLanguageStore } from "../../../stores/languageStore";
import { toUserFriendlyMessage } from "../../../services/errorTelemetryService";
import type { SupportTicket } from "../../../types";
import {
  LifeBuoy,
  RefreshCw,
  CheckCircle2,
  Clock,
  Send,
  X,
  Building2,
  Mail,
  Pencil,
  Trash2,
} from "lucide-vue-next";

const props = defineProps<{
  searchQuery?: string;
}>();

const guichetStore = useGuichetStore();
const languageStore = useLanguageStore();

const tickets = ref<SupportTicket[]>([]);
const isLoading = ref(false);
const statusFilter = ref<"all" | "ouvert" | "en_cours" | "resolu">("all");
const selectedTicket = ref<SupportTicket | null>(null);
const editStatut = ref<"ouvert" | "en_cours" | "resolu">("en_cours");
const editReponse = ref("");
const isSaving = ref(false);
const isEditingTicket = ref(false);
const editTicketContent = ref({ sujet: "", priorite: "normale", message: "" });
const confirmDelete = ref(false);

const loadTickets = async () => {
  isLoading.value = true;
  try {
    tickets.value = await superAdminApi.getSupportTickets();
    if (selectedTicket.value) {
      const updated = tickets.value.find(
        (t) => t.id === selectedTicket.value?.id,
      );
      if (updated) {
        selectedTicket.value = updated;
      }
    }
  } catch (err: any) {
    guichetStore.showToast(
      toUserFriendlyMessage(
        err?.message || "Impossible de charger les tickets support.",
        "super-admin:tickets",
      ),
      "error",
    );
  } finally {
    isLoading.value = false;
  }
};

const openTicket = (ticket: SupportTicket) => {
  selectedTicket.value = ticket;
  isEditingTicket.value = false;
  confirmDelete.value = false;
  editStatut.value =
    ticket.statut === "resolu"
      ? "resolu"
      : ticket.statut === "en_cours"
        ? "en_cours"
        : "en_cours";
  editReponse.value = ticket.reponse_admin || "";
};

const startEditTicketContent = () => {
  if (!selectedTicket.value) return;
  editTicketContent.value = {
    sujet: selectedTicket.value.sujet,
    priorite: selectedTicket.value.priorite || "normale",
    message: selectedTicket.value.message,
  };
  isEditingTicket.value = true;
  confirmDelete.value = false;
};

const saveTicketContent = async () => {
  if (!selectedTicket.value || !editTicketContent.value.message.trim()) return;
  isSaving.value = true;
  try {
    const updated = await superAdminApi.updateSupportTicket(
      selectedTicket.value.id,
      {
        sujet: editTicketContent.value.sujet,
        priorite: editTicketContent.value.priorite,
        message: editTicketContent.value.message.trim(),
      },
    );
    const idx = tickets.value.findIndex((t) => t.id === updated.id);
    if (idx !== -1) tickets.value[idx] = updated;
    selectedTicket.value = updated;
    isEditingTicket.value = false;
    guichetStore.showToast(languageStore.t("Ticket modifié."), "success");
  } catch (err: any) {
    guichetStore.showToast(
      toUserFriendlyMessage(
        err?.message || "Impossible de modifier le ticket.",
        "super-admin:tickets-edit",
      ),
      "error",
    );
  } finally {
    isSaving.value = false;
  }
};

const deleteSelectedTicket = async () => {
  if (!selectedTicket.value) return;
  const id = selectedTicket.value.id;
  isSaving.value = true;
  try {
    await superAdminApi.deleteSupportTicket(id);
    tickets.value = tickets.value.filter((t) => t.id !== id);
    selectedTicket.value = null;
    confirmDelete.value = false;
    guichetStore.showToast(languageStore.t("Ticket supprimé."), "success");
  } catch (err: any) {
    guichetStore.showToast(
      toUserFriendlyMessage(
        err?.message || "Impossible de supprimer le ticket.",
        "super-admin:tickets-delete",
      ),
      "error",
    );
  } finally {
    isSaving.value = false;
  }
};

const submitResponse = async (forcedStatut?: "ouvert" | "en_cours" | "resolu") => {
  if (!selectedTicket.value) return;
  const targetStatut = forcedStatut || editStatut.value;
  isSaving.value = true;
  try {
    const updated = await superAdminApi.respondSupportTicket(
      selectedTicket.value.id,
      targetStatut,
      editReponse.value.trim(),
    );
    const idx = tickets.value.findIndex((t) => t.id === updated.id);
    if (idx !== -1) {
      tickets.value[idx] = updated;
    }
    selectedTicket.value = updated;
    editStatut.value = (updated.statut as "ouvert" | "en_cours" | "resolu") || targetStatut;
    guichetStore.showToast(
      updated.auto_ecole_id
        ? languageStore.t("Ticket mis à jour et notification envoyée à l'établissement.")
        : languageStore.t("Ticket mis à jour."),
      "success",
    );
  } catch (err: any) {
    guichetStore.showToast(
      toUserFriendlyMessage(
        err?.message || "Échec de la mise à jour du ticket.",
        "super-admin:tickets-respond",
      ),
      "error",
    );
  } finally {
    isSaving.value = false;
  }
};

const counts = computed(() => {
  const all = tickets.value.length;
  const ouvert = tickets.value.filter((t) => t.statut === "ouvert").length;
  const en_cours = tickets.value.filter((t) => t.statut === "en_cours").length;
  const resolu = tickets.value.filter((t) => t.statut === "resolu").length;
  return { all, ouvert, en_cours, resolu };
});

const filteredTickets = computed(() => {
  const q = (props.searchQuery || "").trim().toLowerCase();
  return tickets.value.filter((t) => {
    if (statusFilter.value !== "all" && t.statut !== statusFilter.value) {
      return false;
    }
    if (!q) return true;
    return (
      t.nom.toLowerCase().includes(q) ||
      t.email.toLowerCase().includes(q) ||
      t.sujet.toLowerCase().includes(q) ||
      (t.auto_ecole_nom || "").toLowerCase().includes(q) ||
      t.message.toLowerCase().includes(q)
    );
  });
});

const sujetLabels: Record<string, string> = {
  probleme_technique: "Panne logicielle / Bug",
  materiel_imprimante: "Imprimante thermique / Matériel",
  licence_facturation: "Licence & Facturation",
  suggestion: "Amélioration / Demande",
};

const statutMeta = (statut: string) => {
  switch (statut) {
    case "resolu":
      return {
        label: "Résolu",
        cls: "bg-emerald-500/10 text-emerald-700 dark:text-emerald-400 border-emerald-500/25",
      };
    case "en_cours":
      return {
        label: "En cours",
        cls: "bg-amber-500/10 text-amber-700 dark:text-amber-400 border-amber-500/25",
      };
    default:
      return {
        label: "Ouvert",
        cls: "bg-rose-500/10 text-rose-700 dark:text-rose-400 border-rose-500/25",
      };
  }
};

const prioriteMeta = (priorite: string) => {
  const p = (priorite || "").toLowerCase();
  if (p === "urgente" || p === "haute") {
    return "bg-rose-500/10 text-rose-700 dark:text-rose-400 border-rose-500/25";
  }
  return "bg-muted text-muted-foreground border-border";
};

onMounted(loadTickets);

defineExpose({ reload: loadTickets });
</script>

<template>
  <div class="h-full flex flex-col gap-3">
    <!-- Barre supérieure compacte -->
    <div
      class="flex flex-wrap items-center justify-between gap-2 pb-2.5 border-b border-border"
    >
      <div class="flex items-center gap-2.5">
        <div
          class="w-7 h-7 rounded-[4px] bg-brand/10 border border-brand/20 text-brand flex items-center justify-center shrink-0"
        >
          <LifeBuoy class="w-4 h-4" />
        </div>
        <div>
          <h2 class="text-sm font-bold text-foreground">
            {{ $t("Tickets Support & Interventions") }} ({{ filteredTickets.length }})
          </h2>
          <p class="text-[11px] text-muted-foreground">
            {{ $t("Prise en charge, réponse directe et notification temps réel vers l'établissement concerné") }}
          </p>
        </div>
      </div>

      <div class="flex items-center gap-2 flex-wrap">
        <div
          class="inline-flex items-center p-0.5 rounded-[4px] bg-muted border border-border text-[11px] font-medium"
        >
          <button
            type="button"
            @click="statusFilter = 'all'"
            class="px-2.5 py-1 rounded-[3px] transition cursor-pointer"
            :class="
              statusFilter === 'all'
                ? 'bg-card text-foreground font-semibold shadow-2xs'
                : 'text-muted-foreground hover:text-foreground'
            "
          >
            {{ $t("Tous") }} ({{ counts.all }})
          </button>
          <button
            type="button"
            @click="statusFilter = 'ouvert'"
            class="px-2.5 py-1 rounded-[3px] transition cursor-pointer"
            :class="
              statusFilter === 'ouvert'
                ? 'bg-card text-foreground font-semibold shadow-2xs'
                : 'text-muted-foreground hover:text-foreground'
            "
          >
            {{ $t("Ouverts") }} ({{ counts.ouvert }})
          </button>
          <button
            type="button"
            @click="statusFilter = 'en_cours'"
            class="px-2.5 py-1 rounded-[3px] transition cursor-pointer"
            :class="
              statusFilter === 'en_cours'
                ? 'bg-card text-foreground font-semibold shadow-2xs'
                : 'text-muted-foreground hover:text-foreground'
            "
          >
            {{ $t("En cours") }} ({{ counts.en_cours }})
          </button>
          <button
            type="button"
            @click="statusFilter = 'resolu'"
            class="px-2.5 py-1 rounded-[3px] transition cursor-pointer"
            :class="
              statusFilter === 'resolu'
                ? 'bg-card text-foreground font-semibold shadow-2xs'
                : 'text-muted-foreground hover:text-foreground'
            "
          >
            {{ $t("Résolus") }} ({{ counts.resolu }})
          </button>
        </div>

        <button
          type="button"
          @click="loadTickets"
          :disabled="isLoading"
          class="inline-flex items-center gap-1.5 px-2.5 py-1.5 rounded-[4px] border border-border bg-card text-xs font-medium text-foreground hover:bg-muted transition cursor-pointer disabled:opacity-50"
        >
          <RefreshCw class="w-3.5 h-3.5" :class="{ 'animate-spin': isLoading }" />
          <span>{{ $t("Actualiser") }}</span>
        </button>
      </div>
    </div>

    <!-- Corps : Tableau + Panneau d'intervention -->
    <div class="flex-1 min-h-0 flex flex-col lg:flex-row gap-3 overflow-hidden">
      <!-- Tableau -->
      <div
        class="flex-1 min-w-0 rounded-[4px] border border-border bg-card overflow-auto"
      >
        <table class="w-full text-left text-xs border-collapse">
          <thead
            class="sticky top-0 z-10 bg-muted/80 backdrop-blur-xs border-b border-border text-[11px] text-muted-foreground font-mono uppercase tracking-wider whitespace-nowrap"
          >
            <tr>
              <th class="py-2.5 px-3">{{ $t("Statut") }}</th>
              <th class="py-2.5 px-3">{{ $t("Établissement") }}</th>
              <th class="py-2.5 px-3">{{ $t("Demandeur") }}</th>
              <th class="py-2.5 px-3">{{ $t("Sujet") }}</th>
              <th class="py-2.5 px-3 text-center">{{ $t("Priorité") }}</th>
              <th class="py-2.5 px-3 text-right">{{ $t("Date") }}</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-border">
            <tr v-if="filteredTickets.length === 0">
              <td
                colspan="6"
                class="py-12 px-4 text-center text-xs text-muted-foreground"
              >
                {{
                  isLoading
                    ? $t("Chargement des tickets...")
                    : $t("Aucun ticket support pour cette sélection.")
                }}
              </td>
            </tr>
            <tr
              v-for="t in filteredTickets"
              :key="t.id"
              @click="openTicket(t)"
              class="hover:bg-muted/50 cursor-pointer transition-colors"
              :class="selectedTicket?.id === t.id ? 'bg-muted/70' : ''"
            >
              <td class="py-2.5 px-3 align-middle whitespace-nowrap">
                <span
                  class="inline-flex items-center px-2 py-0.5 rounded-[3px] border text-[10px] font-semibold uppercase"
                  :class="statutMeta(t.statut).cls"
                >
                  {{ $t(statutMeta(t.statut).label) }}
                </span>
              </td>
              <td class="py-2.5 px-3 align-middle whitespace-nowrap font-medium text-foreground">
                {{ t.auto_ecole_nom || $t("Général") }}
              </td>
              <td class="py-2.5 px-3 align-middle">
                <div class="font-semibold text-foreground truncate max-w-[160px]">
                  {{ t.nom }}
                </div>
                <div class="text-[10px] text-muted-foreground font-mono truncate max-w-[160px]">
                  {{ t.email }}
                </div>
              </td>
              <td class="py-2.5 px-3 align-middle text-foreground max-w-[220px] truncate">
                {{ sujetLabels[t.sujet] ? $t(sujetLabels[t.sujet]) : $td(t.sujet) }}
              </td>
              <td class="py-2.5 px-3 align-middle whitespace-nowrap text-center">
                <span
                  class="inline-flex items-center px-1.5 py-0.5 rounded-[3px] border text-[10px] font-mono uppercase"
                  :class="prioriteMeta(t.priorite)"
                >
                  {{ t.priorite }}
                </span>
              </td>
              <td class="py-2.5 px-3 align-middle whitespace-nowrap text-right font-mono text-[11px] text-muted-foreground tabular-nums">
                {{ new Date(t.created_at).toLocaleString("fr-FR", { day: "2-digit", month: "2-digit", hour: "2-digit", minute: "2-digit" }) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>

      <!-- Panneau d'intervention -->
      <div
        v-if="selectedTicket"
        class="w-full lg:w-96 shrink-0 rounded-[4px] border border-border bg-card flex flex-col overflow-hidden"
      >
        <div
          class="px-4 py-3 border-b border-border bg-muted/30 flex items-center justify-between gap-2"
        >
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <span
                class="px-1.5 py-0.5 rounded-[3px] border text-[10px] font-semibold uppercase"
                :class="statutMeta(selectedTicket.statut).cls"
              >
                {{ $t(statutMeta(selectedTicket.statut).label) }}
              </span>
              <span class="text-[10px] font-mono text-muted-foreground">
                #{{ selectedTicket.id.slice(0, 8) }}
              </span>
            </div>
            <h3 class="text-xs font-bold text-foreground mt-1 truncate">
              {{ sujetLabels[selectedTicket.sujet] ? $t(sujetLabels[selectedTicket.sujet]) : $td(selectedTicket.sujet) }}
            </h3>
          </div>
          <div class="flex items-center gap-1 shrink-0">
            <button
              type="button"
              @click="startEditTicketContent"
              class="p-1 rounded-[3px] text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
              :title="$t('Modifier le ticket')"
            >
              <Pencil class="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              @click="confirmDelete = !confirmDelete; isEditingTicket = false"
              class="p-1 rounded-[3px] text-muted-foreground hover:text-rose-600 hover:bg-muted transition cursor-pointer"
              :title="$t('Supprimer le ticket')"
            >
              <Trash2 class="w-3.5 h-3.5" />
            </button>
            <button
              type="button"
              @click="selectedTicket = null"
              class="p-1 rounded-[3px] text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
            >
              <X class="w-4 h-4" />
            </button>
          </div>
        </div>

        <div class="p-4 overflow-y-auto space-y-3.5 flex-1 text-xs">
          <!-- Confirmation suppression -->
          <div
            v-if="confirmDelete"
            class="rounded-[4px] border border-rose-500/30 bg-rose-500/10 p-3 flex items-center justify-between gap-2"
          >
            <span class="text-[11px] font-medium text-rose-700 dark:text-rose-400">
              {{ $t("Supprimer ce ticket définitivement ?") }}
            </span>
            <div class="flex items-center gap-1.5 shrink-0">
              <button
                type="button"
                @click="confirmDelete = false"
                class="px-2 py-1 rounded-[3px] border border-border bg-card text-[11px] text-foreground hover:bg-muted cursor-pointer"
              >
                {{ $t("Annuler") }}
              </button>
              <button
                type="button"
                :disabled="isSaving"
                @click="deleteSelectedTicket"
                class="px-2 py-1 rounded-[3px] bg-rose-600 hover:bg-rose-700 text-white text-[11px] font-semibold cursor-pointer disabled:opacity-50"
              >
                {{ $t("Supprimer") }}
              </button>
            </div>
          </div>

          <!-- Édition sujet / priorité / message -->
          <div
            v-if="isEditingTicket"
            class="rounded-[4px] border border-brand/30 bg-muted/20 p-3 space-y-2.5"
          >
            <div class="text-[10px] font-bold uppercase tracking-wider text-brand">
              {{ $t("Modifier le ticket") }}
            </div>
            <div class="grid grid-cols-2 gap-2">
              <input
                v-model="editTicketContent.sujet"
                type="text"
                class="w-full h-7 px-2 rounded-[3px] border border-border bg-background text-[11px]"
                :placeholder="$t('Sujet')"
              />
              <select
                v-model="editTicketContent.priorite"
                class="w-full h-7 px-2 rounded-[3px] border border-border bg-background text-[11px]"
              >
                <option value="normale">{{ $t("Normale") }}</option>
                <option value="urgente">{{ $t("Urgente") }}</option>
                <option value="bloquante">{{ $t("Bloquante") }}</option>
              </select>
            </div>
            <textarea
              v-model="editTicketContent.message"
              rows="3"
              class="w-full p-2 rounded-[3px] border border-border bg-background text-[11px] resize-none"
            ></textarea>
            <div class="flex justify-end gap-1.5">
              <button
                type="button"
                @click="isEditingTicket = false"
                class="px-2.5 py-1 rounded-[3px] border border-border bg-card text-[11px] cursor-pointer"
              >
                {{ $t("Annuler") }}
              </button>
              <button
                type="button"
                :disabled="isSaving || !editTicketContent.message.trim()"
                @click="saveTicketContent"
                class="px-2.5 py-1 rounded-[3px] bg-brand text-white text-[11px] font-semibold cursor-pointer disabled:opacity-50"
              >
                {{ $t("Enregistrer") }}
              </button>
            </div>
          </div>
          <!-- Métadonnées demandeur -->
          <div class="rounded-[4px] border border-border bg-muted/20 p-3 space-y-1.5">
            <div class="flex items-center gap-1.5 text-foreground font-semibold">
              <Building2 class="w-3.5 h-3.5 text-brand shrink-0" />
              <span>{{ selectedTicket.auto_ecole_nom || $t("Général") }}</span>
            </div>
            <div class="text-[11px] text-muted-foreground flex items-center gap-1.5">
              <Mail class="w-3 h-3 shrink-0" />
              <span>{{ selectedTicket.nom }} · {{ selectedTicket.email }}</span>
            </div>
            <div class="text-[10px] font-mono text-muted-foreground">
              {{ $t("Reçu le") }} {{ new Date(selectedTicket.created_at).toLocaleString("fr-FR") }}
            </div>
          </div>

          <!-- Description du problème -->
          <div class="space-y-1">
            <div class="text-[10px] font-bold uppercase tracking-wider text-muted-foreground">
              {{ $t("Description du problème") }}
            </div>
            <div class="p-3 rounded-[4px] border border-border bg-background text-xs text-foreground whitespace-pre-wrap leading-relaxed">
              {{ $td(selectedTicket.message) }}
            </div>
          </div>

          <!-- Statut d'intervention -->
          <div class="space-y-1">
            <label class="block text-[10px] font-bold uppercase tracking-wider text-muted-foreground">
              {{ $t("Statut d'intervention") }}
            </label>
            <select
              v-model="editStatut"
              class="w-full h-8 px-2.5 rounded-[4px] border border-border bg-background text-xs text-foreground focus:outline-none focus:border-brand"
            >
              <option value="ouvert">{{ $t("Ouvert") }}</option>
              <option value="en_cours">{{ $t("En cours de traitement") }}</option>
              <option value="resolu">{{ $t("Résolu / Clôturé") }}</option>
            </select>
          </div>

          <!-- Réponse au client -->
          <div class="space-y-1">
            <label class="block text-[10px] font-bold uppercase tracking-wider text-muted-foreground">
              {{ $t("Réponse / Compte-rendu d'intervention") }}
            </label>
            <textarea
              v-model="editReponse"
              rows="4"
              :placeholder="$t('Saisissez votre réponse technique ou les instructions pour l\'auto-école...')"
              class="w-full p-2.5 rounded-[4px] border border-border bg-background text-xs text-foreground focus:outline-none focus:border-brand resize-none"
            ></textarea>
            <p class="text-[10px] text-muted-foreground">
              {{ $t("Une notification temps réel et push système sera envoyée à l'établissement lors de la validation.") }}
            </p>
          </div>
        </div>

        <!-- Actions pied de panneau -->
        <div
          class="p-3 border-t border-border bg-muted/30 flex items-center justify-between gap-2"
        >
          <div class="flex items-center gap-1.5">
            <button
              v-if="selectedTicket.statut === 'ouvert'"
              type="button"
              :disabled="isSaving"
              @click="submitResponse('en_cours')"
              class="px-2.5 py-1.5 rounded-[4px] border border-border bg-card hover:bg-muted text-[11px] font-semibold text-foreground transition cursor-pointer inline-flex items-center gap-1"
            >
              <Clock class="w-3 h-3 text-amber-500" />
              <span>{{ $t("Prendre en charge") }}</span>
            </button>
            <button
              v-if="selectedTicket.statut !== 'resolu'"
              type="button"
              :disabled="isSaving"
              @click="submitResponse('resolu')"
              class="px-2.5 py-1.5 rounded-[4px] border border-emerald-500/30 bg-emerald-500/10 hover:bg-emerald-500/20 text-[11px] font-semibold text-emerald-700 dark:text-emerald-400 transition cursor-pointer inline-flex items-center gap-1"
            >
              <CheckCircle2 class="w-3 h-3" />
              <span>{{ $t("Clôturer") }}</span>
            </button>
          </div>

          <button
            type="button"
            :disabled="isSaving"
            @click="submitResponse()"
            class="px-3 py-1.5 rounded-[4px] bg-brand hover:bg-brand-dark text-white text-[11px] font-bold transition cursor-pointer inline-flex items-center gap-1.5 disabled:opacity-50"
          >
            <Send class="w-3 h-3" />
            <span>{{ isSaving ? $t("Envoi...") : $t("Enregistrer & Notifier") }}</span>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>
