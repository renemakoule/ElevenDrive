<script setup lang="ts">
import { ref, reactive, computed, watch } from "vue";
import { useAuthStore } from "../../../stores/authStore";
import { useGuichetStore } from "../../../stores/guichetStore";
import { useLanguageStore } from "../../../stores/languageStore";
import {
  Building2,
  CheckCircle2,
  Eye,
  Globe,
  Copy,
  Save,
  Upload,
  Trash2,
} from "lucide-vue-next";
import { compressImageFileToDataUrl } from "../../../utils/imageUpload";

const authStore = useAuthStore();
const guichetStore = useGuichetStore();
const languageStore = useLanguageStore();
const t = (text: string) => languageStore.t(text);

const isSaving = ref(false);
const copiedLink = ref<string | null>(null);
const perms = computed(() => authStore.rolePermissions);

const schoolForm = reactive({
  nom_commercial: authStore.currentSchool?.nom_commercial || "ElevenDrive",
  numero_agrement:
    authStore.currentSchool?.numero_agrement || "Agrément en cours",
  code_unique: authStore.currentSchool?.code_unique || "autoecole",
  pays: authStore.currentSchool?.pays || "Cameroun",
  ville: authStore.currentSchool?.ville || "Douala",
  devise: authStore.currentSchool?.devise || "XAF",
  telephone: authStore.currentSchool?.telephone || "",
  email: authStore.currentSchool?.email || "",
  logo_url: authStore.currentSchool?.logo_url || "",
});

watch(
  () => authStore.currentSchool,
  (s) => {
    if (s) {
      schoolForm.nom_commercial = s.nom_commercial || "ElevenDrive";
      schoolForm.numero_agrement = s.numero_agrement || "Agrément en cours";
      schoolForm.code_unique = s.code_unique || "autoecole";
      schoolForm.pays = s.pays || "Cameroun";
      schoolForm.ville = s.ville || "Douala";
      schoolForm.devise = s.devise || "XAF";
      schoolForm.telephone = s.telephone || "";
      schoolForm.email = s.email || "";
      schoolForm.logo_url = s.logo_url || "";
    }
  },
  { deep: true, immediate: true },
);

const handleLogoUpload = async (e: Event) => {
  if (!perms.value.canManageSchool) return;
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  try {
    schoolForm.logo_url = await compressImageFileToDataUrl(file, 256, 0.88);
    await authStore.updateSchool({ logo_url: schoolForm.logo_url });
    guichetStore.showToast(t("Logo de l'auto-école mis à jour."), "success");
  } catch (err: any) {
    guichetStore.showToast(
      err?.message || t("Impossible de charger le logo."),
      "error",
    );
  }
};

const removeLogo = async () => {
  if (!perms.value.canManageSchool) return;
  schoolForm.logo_url = "";
  try {
    await authStore.updateSchool({ logo_url: "" });
    guichetStore.showToast(t("Logo de l'auto-école supprimé."), "info");
  } catch {}
};

const copyToClipboard = async (text: string, key: string) => {
  if (!text) return;
  try {
    await navigator.clipboard.writeText(text);
    copiedLink.value = key;
    setTimeout(() => {
      copiedLink.value = null;
    }, 2000);
    guichetStore.showToast(t("Lien copié dans le presse-papier !"), "info");
  } catch {}
};

const saveSchool = async () => {
  if (!perms.value.canManageSchool) {
    guichetStore.showToast(
      t("Accès refusé : seul le Directeur peut modifier les informations de l'établissement."),
      "error",
    );
    return;
  }
  if (!schoolForm.nom_commercial.trim()) {
    guichetStore.showToast(t("Le nom de l'auto-école est requis."), "error");
    return;
  }

  isSaving.value = true;
  try {
    await authStore.updateSchool({
      nom_commercial: schoolForm.nom_commercial.trim(),
      numero_agrement: schoolForm.numero_agrement.trim(),
      code_unique: schoolForm.code_unique.trim(),
      pays: schoolForm.pays.trim(),
      ville: schoolForm.ville.trim(),
      devise: schoolForm.devise.trim(),
      telephone: schoolForm.telephone.trim(),
      email: schoolForm.email.trim() || undefined,
      logo_url: schoolForm.logo_url || undefined,
    });
    guichetStore.showToast(
      t("Les informations de l'établissement ont été mises à jour."),
      "success",
    );
  } catch (err: any) {
    guichetStore.showToast(
      err?.message || t("Erreur lors de la mise à jour de l'établissement."),
      "error",
    );
  } finally {
    isSaving.value = false;
  }
};
</script>

<template>
  <div class="space-y-5">
    <div
      class="p-3.5 rounded-[4px] bg-card border border-border flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3"
    >
      <div class="flex items-center gap-3.5 min-w-0">
        <div
          class="w-14 h-14 rounded-[4px] border border-border bg-background flex items-center justify-center overflow-hidden shrink-0"
        >
          <img
            v-if="schoolForm.logo_url"
            :src="schoolForm.logo_url"
            alt="Logo auto-école"
            class="w-full h-full object-contain p-1"
          />
          <Building2 v-else class="w-6 h-6 text-brand" />
        </div>
        <div class="min-w-0">
          <h3 class="text-sm font-semibold text-foreground truncate">
            {{ schoolForm.nom_commercial }}
          </h3>
          <p class="text-[11px] text-muted-foreground mt-0.5">
            {{ $t("Agrément :") }}
            <span class="font-medium text-foreground">{{
              schoolForm.numero_agrement
            }}</span>
          </p>
          <p class="text-[11px] text-brand font-mono">
            /{{ schoolForm.code_unique }}
          </p>
        </div>
      </div>

      <div class="flex items-center gap-2 shrink-0 flex-wrap">
        <template v-if="perms.canManageSchool">
          <label
            class="inline-flex h-7 items-center gap-1.5 rounded-[4px] border border-border bg-background px-2.5 text-[11px] font-medium text-foreground hover:bg-muted transition cursor-pointer"
          >
            <Upload class="w-3 h-3 text-brand" />
            <span>{{ schoolForm.logo_url ? $t("Changer le logo") : $t("Importer un logo") }}</span>
            <input
              type="file"
              accept="image/png,image/jpeg,image/webp"
              class="hidden"
              @change="handleLogoUpload"
            />
          </label>
          <button
            v-if="schoolForm.logo_url"
            type="button"
            @click="removeLogo"
            class="inline-flex h-7 items-center justify-center rounded-[4px] border border-border bg-background px-2 text-muted-foreground hover:text-destructive transition cursor-pointer"
            :title="$t('Supprimer le logo')"
          >
            <Trash2 class="w-3 h-3" />
          </button>
        </template>
        <span
          v-else
          class="inline-flex items-center gap-1 px-2 py-0.5 rounded-[3px] text-[11px] font-medium bg-muted text-muted-foreground border border-border"
        >
          <Eye class="w-3 h-3" />
          {{ $t("Lecture seule") }}
        </span>
      </div>
    </div>

    <form @submit.prevent="saveSchool" class="space-y-4">
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Nom Commercial de l'Auto-École *") }}
          </label>
          <input
            v-model="schoolForm.nom_commercial"
            type="text"
            :disabled="!perms.canManageSchool"
            required
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm font-semibold focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          />
        </div>

        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Identifiant Web Unique (URL & QR Code) *") }}
          </label>
          <input
            v-model="schoolForm.code_unique"
            type="text"
            :disabled="!perms.canManageSchool"
            required
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm font-mono focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          />
        </div>

        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Numéro d'Agrément Ministériel *") }}
          </label>
          <input
            v-model="schoolForm.numero_agrement"
            type="text"
            :disabled="!perms.canManageSchool"
            required
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm font-mono focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          />
        </div>

        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Pays du Siège Social") }}
          </label>
          <input
            v-model="schoolForm.pays"
            type="text"
            :disabled="!perms.canManageSchool"
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          />
        </div>

        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Ville du Siège") }}
          </label>
          <input
            v-model="schoolForm.ville"
            type="text"
            :disabled="!perms.canManageSchool"
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          />
        </div>

        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Devise Comptable Officielle") }}
          </label>
          <select
            v-model="schoolForm.devise"
            :disabled="!perms.canManageSchool"
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          >
            <option value="XAF">{{ $t("FCFA (XAF - Afrique Centrale)") }}</option>
            <option value="XOF">{{ $t("FCFA (XOF - Afrique de l'Ouest)") }}</option>
            <option value="GNF">{{ $t("Franc Guinéen (GNF)") }}</option>
            <option value="EUR">{{ $t("Euro (€)") }}</option>
            <option value="USD">{{ $t("Dollar ($)") }}</option>
          </select>
        </div>

        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Téléphone Standard de l'Établissement") }}
          </label>
          <input
            v-model="schoolForm.telephone"
            type="tel"
            :disabled="!perms.canManageSchool"
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          />
        </div>

        <div>
          <label class="block text-xs font-semibold text-muted-foreground mb-1.5">
            {{ $t("Email Officiel de Contact") }}
          </label>
          <input
            v-model="schoolForm.email"
            type="email"
            :disabled="!perms.canManageSchool"
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition disabled:opacity-70 disabled:cursor-not-allowed"
          />
        </div>
      </div>

      <!-- Lien d'accès Mobiles & PWA -->
      <div class="pt-4 border-t border-border mt-4">
        <h3
          class="text-xs font-bold uppercase text-muted-foreground tracking-wider mb-3 flex items-center gap-1.5"
        >
          <Globe class="w-3.5 h-3.5 text-brand" /> {{ $t("Lien d'accès Web Unique (Élèves, Moniteurs & Inscriptions)") }}
        </h3>

        <div
          class="p-3 rounded-xl bg-muted/40 border border-border flex items-center justify-between"
        >
          <div class="min-w-0 pr-2">
            <div class="text-xs font-bold text-foreground">
              {{ $t("Portail Web Officiel de l'Auto-École") }}
            </div>
            <div class="text-[11px] font-mono text-muted-foreground truncate">
              {{
                authStore.schoolAccessLinks?.portal_url ||
                `https://autoecole.app/${schoolForm.code_unique}`
              }}
            </div>
          </div>
          <button
            type="button"
            @click="
              copyToClipboard(
                authStore.schoolAccessLinks?.portal_url ||
                  `https://autoecole.app/${schoolForm.code_unique}`,
                'portal',
              )
            "
            class="p-1.5 rounded-lg bg-card border border-border hover:bg-muted text-muted-foreground hover:text-foreground transition shrink-0"
            :title="$t('Copier le lien d\'accès unique')"
          >
            <CheckCircle2
              v-if="copiedLink === 'portal'"
              class="w-4 h-4 text-emerald-500"
            />
            <Copy v-else class="w-4 h-4" />
          </button>
        </div>
      </div>

      <!-- Bouton Sauvegarder uniquement si Directeur -->
      <div v-if="perms.canManageSchool" class="flex justify-end pt-2">
        <button
          type="submit"
          :disabled="isSaving"
          class="inline-flex h-9 items-center gap-2 px-4 rounded-[4px] bg-brand hover:bg-brand-dark text-white font-semibold text-xs transition disabled:opacity-50 cursor-pointer"
        >
          <Save class="w-3.5 h-3.5" />
          <span>
            {{ isSaving ? $t("Enregistrement...") : $t("Enregistrer l'établissement") }}
          </span>
        </button>
      </div>
    </form>
  </div>
</template>
