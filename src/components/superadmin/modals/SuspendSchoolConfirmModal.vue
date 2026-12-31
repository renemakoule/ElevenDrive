<script setup lang="ts">
import type { SchoolItemSummary } from "../../../types";
import { AlertTriangle, Power, X, Loader2 } from "lucide-vue-next";

defineProps<{
  isOpen: boolean;
  school: SchoolItemSummary | null;
  isLoading: boolean;
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "confirm"): void;
}>();
</script>

<template>
  <div
    v-if="isOpen && school"
    class="fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50 backdrop-blur-xs select-none"
    @click.self="emit('close')"
  >
    <div
      class="w-full max-w-md rounded-[4px] border border-border bg-card shadow-sm overflow-hidden text-foreground"
    >
      <!-- En-tête -->
      <div
        class="px-4 py-3 border-b border-border flex items-center justify-between"
        :class="
          school.est_actif ? 'bg-destructive/10' : 'bg-brand/10'
        "
      >
        <div
          class="flex items-center gap-2 text-xs font-bold"
          :class="school.est_actif ? 'text-destructive' : 'text-brand'"
        >
          <AlertTriangle v-if="school.est_actif" class="w-4 h-4 shrink-0" />
          <Power v-else class="w-4 h-4 shrink-0" />
          <span>
            {{
              school.est_actif
                ? $t("Confirmer la suspension de l'établissement")
                : $t("Confirmer la réactivation de l'établissement")
            }}
          </span>
        </div>
        <button
          type="button"
          @click="emit('close')"
          :disabled="isLoading"
          class="p-1 rounded-[3px] text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer"
        >
          <X class="w-4 h-4" />
        </button>
      </div>

      <!-- Corps -->
      <div class="p-4 space-y-3 text-xs">
        <p class="text-foreground leading-relaxed">
          <template v-if="school.est_actif">
            {{ $t("Vous êtes sur le point de suspendre l'accès à") }}
            <strong class="font-semibold">{{ school.nom_commercial }}</strong>
            (<span class="font-mono text-muted-foreground">/{{ school.code_unique }}</span>).
          </template>
          <template v-else>
            {{ $t("Vous êtes sur le point de réactiver l'accès à") }}
            <strong class="font-semibold">{{ school.nom_commercial }}</strong>
            (<span class="font-mono text-muted-foreground">/{{ school.code_unique }}</span>).
          </template>
        </p>

        <div
          class="rounded-[4px] border p-2.5 text-[11px] leading-relaxed"
          :class="
            school.est_actif
              ? 'border-destructive/30 bg-destructive/5 text-destructive'
              : 'border-brand/30 bg-brand/5 text-foreground'
          "
        >
          <template v-if="school.est_actif">
            {{ $t("Tous les utilisateurs connectés (Directeur, Secrétaires, Moniteurs et Élèves) seront immédiatement déconnectés en temps réel et ne pourront plus accéder à la plateforme.") }}
          </template>
          <template v-else>
            {{ $t("Tous les collaborateurs, moniteurs et élèves de cette auto-école retrouveront immédiatement l'accès à leurs espaces respectifs.") }}
          </template>
        </div>
      </div>

      <!-- Actions -->
      <div
        class="px-4 py-3 border-t border-border bg-muted/20 flex items-center justify-end gap-2"
      >
        <button
          type="button"
          @click="emit('close')"
          :disabled="isLoading"
          class="h-8 px-3 rounded-[4px] border border-border bg-card text-xs font-medium text-foreground hover:bg-muted transition cursor-pointer disabled:opacity-50"
        >
          {{ $t("Annuler") }}
        </button>

        <button
          type="button"
          @click="emit('confirm')"
          :disabled="isLoading"
          class="h-8 px-3.5 rounded-[4px] text-xs font-semibold text-white flex items-center gap-1.5 transition cursor-pointer disabled:opacity-50"
          :class="
            school.est_actif
              ? 'bg-destructive hover:bg-destructive/90'
              : 'bg-brand hover:bg-brand-dark'
          "
        >
          <Loader2 v-if="isLoading" class="w-3.5 h-3.5 animate-spin" />
          <Power v-else class="w-3.5 h-3.5" />
          <span>
            {{
              school.est_actif
                ? $t("Confirmer la suspension")
                : $t("Confirmer la réactivation")
            }}
          </span>
        </button>
      </div>
    </div>
  </div>
</template>
