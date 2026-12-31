<script setup lang="ts">
import {
  Power,
  ExternalLink,
  X,
  Edit3,
  ShieldCheck,
  Layers,
  Trash2,
  Monitor,
  Calendar,
  MapPin,
  Building2,
  Phone,
  User,
} from "lucide-vue-next";
import type { SchoolItemSummary } from "../../../types";

defineProps<{
  school: SchoolItemSummary;
}>();

const emit = defineEmits<{
  (e: "toggle-status", school: SchoolItemSummary): void;
  (e: "edit", school: SchoolItemSummary): void;
  (e: "manage-licence", school: SchoolItemSummary): void;
  (e: "manage-modules", school: SchoolItemSummary): void;
  (e: "delete", school: SchoolItemSummary): void;
  (e: "close"): void;
}>();

const formatFCFA = (val: number) => (val || 0).toLocaleString("fr-FR");
</script>

<template>
  <!-- Drawer latéral superposé pour préserver 100% de la largeur du tableau -->
  <div
    class="fixed inset-0 z-40 flex justify-end bg-black/40 select-none"
    @click.self="emit('close')"
  >
    <aside
      class="h-full w-full sm:w-[410px] bg-card border-l border-border flex flex-col overflow-hidden text-foreground"
    >
      <!-- 1. En-tête fixe -->
      <header
        class="px-4 py-3 border-b border-border flex items-start justify-between gap-3 bg-card shrink-0"
      >
        <div class="min-w-0">
          <div class="flex items-center gap-2 flex-wrap">
            <h3 class="text-sm font-bold text-foreground truncate">
              {{ school.nom_commercial }}
            </h3>
            <span
              class="inline-flex items-center gap-1 px-1.5 py-0.5 rounded-[3px] text-[10px] font-semibold border"
              :class="
                school.est_actif
                  ? 'bg-brand/10 text-brand border-brand/30'
                  : 'bg-destructive/10 text-destructive border-destructive/30'
              "
            >
              <span
                class="w-1.5 h-1.5 rounded-full"
                :class="school.est_actif ? 'bg-brand' : 'bg-destructive'"
              />
              {{ school.est_actif ? $t("ACTIF") : $t("SUSPENDU") }}
            </span>
          </div>
          <p class="text-[11px] text-muted-foreground mt-0.5 flex items-center gap-1.5">
            <User class="w-3 h-3 text-brand shrink-0" />
            <span class="truncate">
              {{ $t("Directeur :") }}
              <strong class="text-foreground font-medium">{{
                school.directeur_nom || $t("Non assigné")
              }}</strong>
            </span>
          </p>
        </div>

        <button
          type="button"
          @click="emit('close')"
          class="p-1.5 rounded-[4px] text-muted-foreground hover:text-foreground hover:bg-muted transition cursor-pointer shrink-0"
          :title="$t('Fermer (Échap)')"
        >
          <X class="w-4 h-4" />
        </button>
      </header>

      <!-- 2. Corps scrollable structuré -->
      <div class="flex-1 overflow-y-auto p-4 space-y-4">
        <!-- Bloc Licence & Postes -->
        <section
          class="rounded-[4px] border border-border bg-muted/30 p-3 space-y-2.5"
        >
          <div class="flex items-center justify-between">
            <span
              class="text-[10px] font-semibold uppercase tracking-wider text-muted-foreground"
            >
              {{ $t("Licence & Quotas") }}
            </span>
            <span
              class="px-2 py-0.5 rounded-[3px] text-[10px] font-mono font-bold border"
              :class="
                school.statut_licence === 'ACTIVE'
                  ? 'bg-brand/10 text-brand border-brand/30'
                  : 'bg-destructive/10 text-destructive border-destructive/30'
              "
            >
              {{ school.type_licence || "ANNUEL" }} ·
              {{
                school.statut_licence ||
                (school.est_actif ? "ACTIVE" : "SUSPENDUE")
              }}
            </span>
          </div>

          <div class="grid grid-cols-2 gap-2 text-xs">
            <div
              class="rounded-[4px] border border-border bg-card px-2.5 py-2 flex items-center gap-2"
            >
              <Monitor class="w-3.5 h-3.5 text-brand shrink-0" />
              <div class="min-w-0">
                <div class="text-[10px] text-muted-foreground">{{ $t("Postes") }}</div>
                <div class="font-mono font-semibold text-foreground">
                  {{ school.machines_actives || 0 }} /
                  {{ school.max_machines || 3 }}
                </div>
              </div>
            </div>

            <div
              class="rounded-[4px] border border-border bg-card px-2.5 py-2 flex items-center gap-2"
            >
              <Calendar class="w-3.5 h-3.5 text-brand shrink-0" />
              <div class="min-w-0">
                <div class="text-[10px] text-muted-foreground">{{ $t("Échéance") }}</div>
                <div class="font-mono font-semibold text-foreground truncate">
                  {{ school.jours_restants ?? 365 }}j ·
                  {{
                    school.date_expiration_licence
                      ? new Date(
                          school.date_expiration_licence,
                        ).toLocaleDateString("fr-FR")
                      : "—"
                  }}
                </div>
              </div>
            </div>
          </div>
        </section>

        <!-- Résumé compact en 3 colonnes -->
        <section class="grid grid-cols-3 gap-2 text-xs">
          <div class="rounded-[4px] border border-border bg-card p-2.5">
            <span class="text-[10px] text-muted-foreground">{{ $t("Agences") }}</span>
            <div class="text-sm font-bold font-mono text-foreground mt-0.5">
              {{ school.agences_count }}
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-card p-2.5">
            <span class="text-[10px] text-muted-foreground">{{ $t("Devise") }}</span>
            <div class="text-sm font-bold font-mono text-foreground mt-0.5">
              {{ school.devise }}
            </div>
          </div>
          <div class="rounded-[4px] border border-border bg-card p-2.5">
            <span class="text-[10px] text-muted-foreground">{{ $t("Volume") }}</span>
            <div class="text-sm font-bold font-mono text-foreground mt-0.5 truncate">
              {{ formatFCFA(school.total_volume) }}
            </div>
          </div>
        </section>

        <!-- Registre & Contact -->
        <section
          class="rounded-[4px] border border-border bg-card divide-y divide-border text-xs"
        >
          <div class="px-3 py-2 flex items-center justify-between gap-3">
            <span class="text-[11px] text-muted-foreground shrink-0"
              >{{ $t("Agrément") }}</span
            >
            <span class="font-mono font-medium text-foreground truncate">
              {{ school.numero_agrement }}
            </span>
          </div>
          <div class="px-3 py-2 flex items-center justify-between gap-3">
            <span class="text-[11px] text-muted-foreground shrink-0"
              >{{ $t("Lien Web") }}</span
            >
            <span class="font-mono text-brand truncate">
              /{{ school.code_unique }}
            </span>
          </div>
          <div class="px-3 py-2 flex items-center justify-between gap-3">
            <span class="text-[11px] text-muted-foreground shrink-0"
              >{{ $t("Téléphone") }}</span
            >
            <span class="font-mono text-foreground truncate">
              {{ school.telephone }}
            </span>
          </div>
          <div class="px-3 py-2 flex items-center justify-between gap-3">
            <span class="text-[11px] text-muted-foreground shrink-0"
              >{{ $t("Localisation") }}</span
            >
            <span class="text-foreground truncate">
              {{ school.ville || "Douala" }}, {{ school.pays }}
            </span>
          </div>
        </section>

        <!-- Agences & Succursales -->
        <section class="space-y-2">
          <div
            class="text-[10px] text-muted-foreground uppercase font-semibold tracking-wider flex items-center gap-1.5"
          >
            <Building2 class="w-3.5 h-3.5 text-brand" />
            <span>
              {{ $t("Agences") }} ({{ school.agences?.length || school.agences_count || 1 }})
            </span>
          </div>

          <div
            v-if="school.agences && school.agences.length > 0"
            class="space-y-1.5"
          >
            <div
              v-for="ag in school.agences"
              :key="ag.id"
              class="p-2.5 rounded-[4px] bg-muted/30 border border-border text-[11px] space-y-1"
            >
              <div
                class="flex items-center justify-between font-semibold text-foreground"
              >
                <span class="truncate">{{ ag.nom }}</span>
                <span
                  v-if="ag.est_siege"
                  class="px-1.5 py-0.5 rounded-[3px] text-[9px] bg-brand/10 text-brand font-semibold border border-brand/20"
                >
                  {{ $t("Siège") }}
                </span>
              </div>
              <div
                class="text-[10.5px] text-muted-foreground flex items-start gap-1"
              >
                <MapPin class="w-3 h-3 shrink-0 mt-0.5" />
                <span>
                  {{ ag.adresse ? `${ag.adresse}, ` : ""
                  }}{{ ag.commune ? `${ag.commune}, ` : ""
                  }}{{ ag.ville || school.ville || "Douala" }}
                </span>
              </div>
              <div
                v-if="ag.telephone"
                class="text-[10.5px] text-muted-foreground font-mono flex items-center gap-1"
              >
                <Phone class="w-3 h-3 shrink-0" />
                <span>{{ ag.telephone }}</span>
              </div>
            </div>
          </div>
          <div v-else class="text-[11px] text-muted-foreground font-mono">
            {{ $t("Siège social :") }} {{ school.ville || "Douala" }}
          </div>
        </section>
      </div>

      <!-- 3. Pied d'actions fixe toujours visible -->
      <footer
        class="p-3.5 border-t border-border bg-muted/20 space-y-2 shrink-0"
      >
        <div class="grid grid-cols-2 gap-2">
          <button
            type="button"
            @click="emit('edit', school)"
            class="h-8 px-2.5 rounded-[4px] text-[11px] font-medium bg-card hover:bg-muted text-foreground border border-border flex items-center justify-center gap-1.5 transition cursor-pointer"
          >
            <Edit3 class="w-3.5 h-3.5 text-brand" />
            <span>{{ $t("Modifier") }}</span>
          </button>

          <button
            type="button"
            @click="emit('manage-licence', school)"
            class="h-8 px-2.5 rounded-[4px] text-[11px] font-medium bg-card hover:bg-muted text-foreground border border-border flex items-center justify-center gap-1.5 transition cursor-pointer"
          >
            <ShieldCheck class="w-3.5 h-3.5 text-brand" />
            <span>{{ $t("Licence & Postes") }}</span>
          </button>

          <button
            type="button"
            @click="emit('manage-modules', school)"
            class="h-8 px-2.5 rounded-[4px] text-[11px] font-medium bg-card hover:bg-muted text-foreground border border-border flex items-center justify-center gap-1.5 transition cursor-pointer"
          >
            <Layers class="w-3.5 h-3.5 text-brand" />
            <span>{{ $t("Modules") }}</span>
          </button>

          <button
            type="button"
            @click="emit('toggle-status', school)"
            :class="[
              'h-8 px-2.5 rounded-[4px] text-[11px] font-medium border flex items-center justify-center gap-1.5 transition cursor-pointer',
              school.est_actif
                ? 'bg-destructive/10 text-destructive border-destructive/30 hover:bg-destructive/20'
                : 'bg-brand/10 text-brand border-brand/30 hover:bg-brand/20',
            ]"
          >
            <Power class="w-3.5 h-3.5" />
            <span>{{ school.est_actif ? $t("Suspendre") : $t("Activer") }}</span>
          </button>
        </div>

        <div class="flex items-center gap-2">
          <a
            :href="'/' + school.code_unique"
            target="_blank"
            class="flex-1 h-8 px-2.5 rounded-[4px] text-[11px] font-medium text-foreground bg-card border border-border hover:bg-muted flex items-center justify-center gap-1.5 transition"
          >
            <span>{{ $t("Ouvrir le Portail Web") }}</span>
            <ExternalLink class="w-3 h-3" />
          </a>

          <button
            type="button"
            @click="emit('delete', school)"
            :title="$t('Supprimer définitivement l\'auto-école')"
            class="h-8 px-2.5 rounded-[4px] text-destructive bg-card hover:bg-destructive/10 border border-destructive/30 flex items-center justify-center transition cursor-pointer"
          >
            <Trash2 class="w-3.5 h-3.5" />
          </button>
        </div>
      </footer>
    </aside>
  </div>
</template>
