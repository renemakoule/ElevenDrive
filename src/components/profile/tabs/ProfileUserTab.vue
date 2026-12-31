<script setup lang="ts">
import { ref, reactive, computed, watch } from "vue";
import { useAuthStore } from "../../../stores/authStore";
import { useGuichetStore } from "../../../stores/guichetStore";
import { useLanguageStore } from "../../../stores/languageStore";
import {
  Phone,
  Mail,
  MapPin,
  ShieldCheck,
  Award,
  Car,
  Lock,
  Save,
  Camera,
  Trash2,
  Eye,
  EyeOff,
} from "lucide-vue-next";
import { compressImageFileToDataUrl } from "../../../utils/imageUpload";

export interface RoleBadgeMeta {
  label: string;
  badgeClass: string;
  description: string;
  permissionsList: string[];
}

const props = defineProps<{
  roleBadgeMeta: RoleBadgeMeta;
}>();

const authStore = useAuthStore();
const guichetStore = useGuichetStore();
const languageStore = useLanguageStore();
const t = (text: string) => languageStore.t(text);

const isSaving = ref(false);
const showPin = ref(false);
const showNewPwd = ref(false);
const showConfirmPwd = ref(false);
const perms = computed(() => authStore.rolePermissions);
const eleveDossier = computed(() => guichetStore.activeDossierDetail);
const moniteurVehicule = computed(() => guichetStore.vehicules?.[0] || null);

const userForm = reactive({
  nom: authStore.currentUser.nom || "",
  prenom: authStore.currentUser.prenom || "",
  telephone: authStore.currentUser.telephone || "",
  email: authStore.currentUser.email || "",
  agence:
    authStore.currentAgence?.nom ||
    authStore.currentUser.agence ||
    "Agence Principale",
  dossier: authStore.currentUser.dossier || "",
  photo_url: authStore.currentUser.photo_url || "",
  code_pin_manager: authStore.currentUser.code_pin_manager || "",
  nouveau_mot_de_passe: "",
  confirmer_mot_de_passe: "",
});

const syncFromStore = () => {
  userForm.nom = authStore.currentUser.nom || "";
  userForm.prenom = authStore.currentUser.prenom || "";
  userForm.telephone = authStore.currentUser.telephone || "";
  userForm.email = authStore.currentUser.email || "";
  userForm.agence =
    authStore.currentAgence?.nom ||
    authStore.currentUser.agence ||
    "Agence Principale";
  userForm.dossier =
    eleveDossier.value?.dossier?.numero_dossier ||
    authStore.currentUser.dossier ||
    "";
  userForm.photo_url = authStore.currentUser.photo_url || "";
  userForm.code_pin_manager = authStore.currentUser.code_pin_manager || "";
};

const handlePhotoUpload = async (e: Event) => {
  const file = (e.target as HTMLInputElement).files?.[0];
  if (!file) return;
  try {
    userForm.photo_url = await compressImageFileToDataUrl(file, 256, 0.85);
    await authStore.updateUserProfile({ photo_url: userForm.photo_url });
    guichetStore.showToast(t("Photo de profil mise à jour."), "success");
  } catch (err: any) {
    guichetStore.showToast(
      err?.message || t("Impossible de charger la photo."),
      "error",
    );
  }
};

const removePhoto = async () => {
  userForm.photo_url = "";
  try {
    await authStore.updateUserProfile({ photo_url: "" });
    guichetStore.showToast(t("Photo de profil supprimée."), "info");
  } catch {}
};

watch(
  () => [authStore.currentUser, authStore.currentAgence, eleveDossier.value],
  () => syncFromStore(),
  { deep: true, immediate: true },
);

const saveUserProfile = async () => {
  if (!userForm.nom.trim() || !userForm.prenom.trim()) {
    guichetStore.showToast(t("Le nom et le prénom sont obligatoires."), "error");
    return;
  }
  if (
    perms.value.canChangePassword &&
    userForm.nouveau_mot_de_passe &&
    userForm.nouveau_mot_de_passe !== userForm.confirmer_mot_de_passe
  ) {
    guichetStore.showToast(
      t("Les mots de passe saisis ne correspondent pas."),
      "error",
    );
    return;
  }
  if (
    perms.value.canConfigurePin &&
    userForm.code_pin_manager &&
    !/^\d{4}$/.test(userForm.code_pin_manager.trim())
  ) {
    guichetStore.showToast(
      t("Le code PIN Manager doit être composé exactement de 4 chiffres."),
      "error",
    );
    return;
  }

  isSaving.value = true;
  try {
    await authStore.updateUserProfile({
      nom: userForm.nom.trim(),
      prenom: userForm.prenom.trim(),
      telephone: userForm.telephone.trim(),
      email: userForm.email.trim() || undefined,
      photo_url: userForm.photo_url || undefined,
      code_pin_manager: perms.value.canConfigurePin
        ? userForm.code_pin_manager.trim() || undefined
        : undefined,
      nouveau_mot_de_passe: perms.value.canChangePassword
        ? userForm.nouveau_mot_de_passe || undefined
        : undefined,
    });
    guichetStore.showToast(
      `${t("Profil")} ${t(props.roleBadgeMeta.label)} ${t("mis à jour avec succès.")}`,
      "success",
    );
    userForm.nouveau_mot_de_passe = "";
    userForm.confirmer_mot_de_passe = "";
  } catch (err: any) {
    guichetStore.showToast(
      err?.message || t("Erreur lors de la sauvegarde du profil."),
      "error",
    );
  } finally {
    isSaving.value = false;
  }
};
</script>

<template>
  <div class="space-y-5">
    <!-- Carte d'identité & upload photo de profil -->
    <div
      class="p-3.5 rounded-[4px] bg-card border border-border flex flex-col sm:flex-row items-start sm:items-center justify-between gap-3"
    >
      <div class="flex items-center gap-3.5 min-w-0">
        <div class="relative shrink-0">
          <div
            class="w-14 h-14 rounded-[4px] border border-border bg-muted/40 text-foreground flex items-center justify-center font-semibold text-base uppercase overflow-hidden"
          >
            <img
              v-if="userForm.photo_url"
              :src="userForm.photo_url"
              alt="Photo de profil"
              class="w-full h-full object-cover"
            />
            <span v-else>{{ userForm.prenom?.[0] || "U" }}</span>
          </div>
          <label
            class="absolute -bottom-1.5 -right-1.5 flex h-6 w-6 items-center justify-center rounded-[4px] border border-border bg-card text-foreground hover:bg-muted transition cursor-pointer"
            :title="$t('Changer la photo de profil')"
          >
            <Camera class="h-3 w-3" />
            <input
              type="file"
              accept="image/png,image/jpeg,image/webp"
              class="hidden"
              @change="handlePhotoUpload"
            />
          </label>
        </div>

        <div class="min-w-0">
          <div class="font-semibold text-sm text-foreground flex items-center gap-2 flex-wrap">
            <span class="truncate">{{ userForm.prenom }} {{ userForm.nom }}</span>
            <span
              class="text-[10px] font-medium px-2 py-0.5 rounded-[3px] border border-border bg-muted/50 text-muted-foreground"
            >
              {{ roleBadgeMeta.label }}
            </span>
          </div>
          <div
            class="text-[11px] text-muted-foreground mt-1 flex flex-wrap gap-x-3 gap-y-0.5"
          >
            <span v-if="userForm.telephone" class="flex items-center gap-1">
              <Phone class="w-3 h-3" />
              {{ userForm.telephone }}
            </span>
            <span v-if="userForm.email" class="flex items-center gap-1">
              <Mail class="w-3 h-3" />
              {{ userForm.email }}
            </span>
            <span v-if="userForm.agence" class="flex items-center gap-1">
              <MapPin class="w-3 h-3 text-brand" />
              {{ userForm.agence }}
            </span>
          </div>
        </div>
      </div>

      <div class="flex items-center gap-2 shrink-0">
        <label
          class="inline-flex h-7 items-center gap-1.5 rounded-[4px] border border-border bg-background px-2.5 text-[11px] font-medium text-foreground hover:bg-muted transition cursor-pointer"
        >
          <Camera class="h-3 w-3 text-brand" />
          <span>{{ $t("Importer photo") }}</span>
          <input
            type="file"
            accept="image/png,image/jpeg,image/webp"
            class="hidden"
            @change="handlePhotoUpload"
          />
        </label>
        <button
          v-if="userForm.photo_url"
          type="button"
          @click="removePhoto"
          class="inline-flex h-7 items-center justify-center rounded-[4px] border border-border bg-background px-2 text-muted-foreground hover:text-destructive transition cursor-pointer"
          :title="$t('Supprimer la photo')"
        >
          <Trash2 class="h-3 w-3" />
        </button>
      </div>
    </div>

    <!-- SECTION SPÉCIFIQUE RÔLE ÉLÈVE : Dossier d'Inscription & Progression -->
    <div
      v-if="perms.isEleve"
      class="p-4 rounded-[4px] bg-purple-500/5 border border-purple-500/20 space-y-3"
    >
      <div class="flex items-center justify-between">
        <h3
          class="text-xs font-bold uppercase tracking-wider text-purple-600 dark:text-purple-400 flex items-center gap-1.5"
        >
          <Award class="w-4 h-4" /> {{ $t("Mon Dossier Candidat Permis") }}
        </h3>
        <span
          class="text-xs font-mono font-bold px-2.5 py-0.5 rounded bg-purple-500/10 text-purple-600 dark:text-purple-300"
        >
          N° {{ userForm.dossier || $t("En cours d'attribution") }}
        </span>
      </div>

      <div
        v-if="eleveDossier"
        class="grid grid-cols-2 sm:grid-cols-4 gap-3 pt-1"
      >
        <div class="p-2.5 rounded bg-card border border-border">
          <div class="text-[10px] text-muted-foreground">{{ $t("Formule inscrite") }}</div>
          <div class="text-xs font-bold text-foreground truncate">
            {{ eleveDossier.formule?.intitule ? $td(eleveDossier.formule.intitule) : $t("Permis B") }}
          </div>
        </div>
        <div class="p-2.5 rounded bg-card border border-border">
          <div class="text-[10px] text-muted-foreground">{{ $t("Séances Code") }}</div>
          <div class="text-xs font-bold text-foreground">
            {{ eleveDossier.dossier.heures_code_effectuees }} /
            {{ eleveDossier.formule?.heures_theoriques || 20 }}h
          </div>
        </div>
        <div class="p-2.5 rounded bg-card border border-border">
          <div class="text-[10px] text-muted-foreground">{{ $t("Heures Conduite") }}</div>
          <div class="text-xs font-bold text-foreground">
            {{ eleveDossier.dossier.heures_conduite_effectuees }} /
            {{ eleveDossier.formule?.heures_pratiques || 20 }}h
          </div>
        </div>
        <div class="p-2.5 rounded bg-card border border-border">
          <div class="text-[10px] text-muted-foreground">{{ $t("Solde Restant") }}</div>
          <div
            class="text-xs font-bold"
            :class="
              eleveDossier.dossier.solde_restant <= 0
                ? 'text-emerald-500'
                : 'text-amber-500'
            "
          >
            {{
              (eleveDossier.dossier.solde_restant || 0).toLocaleString("fr-FR")
            }}
            FCFA
          </div>
        </div>
      </div>
    </div>

    <!-- SECTION SPÉCIFIQUE RÔLE MONITEUR : Affectation Pédagogique & Flotte -->
    <div
      v-if="perms.isMoniteur"
      class="p-4 rounded-[4px] bg-sky-500/5 border border-sky-500/20 space-y-3"
    >
      <h3
        class="text-xs font-bold uppercase tracking-wider text-sky-600 dark:text-sky-400 flex items-center gap-1.5"
      >
        <Car class="w-4 h-4" /> {{ $t("Affectation Pédagogique & Flotte") }}
      </h3>
      <div class="grid grid-cols-1 sm:grid-cols-3 gap-3">
        <div class="p-2.5 rounded bg-card border border-border">
          <div class="text-[10px] text-muted-foreground">
            {{ $t("Agence de rattachement") }}
          </div>
          <div class="text-xs font-bold text-foreground">
            {{ userForm.agence }}
          </div>
        </div>
        <div class="p-2.5 rounded bg-card border border-border">
          <div class="text-[10px] text-muted-foreground">
            {{ $t("Véhicule d'instruction") }}
          </div>
          <div class="text-xs font-bold text-foreground">
            {{
              moniteurVehicule
                ? `${moniteurVehicule.marque_modele} (${moniteurVehicule.immatriculation})`
                : $t("Flotte Auto-École")
            }}
          </div>
        </div>
        <div class="p-2.5 rounded bg-card border border-border">
          <div class="text-[10px] text-muted-foreground">
            {{ $t("Statut Instructeur") }}
          </div>
          <div class="text-xs font-bold text-emerald-500">
            {{ $t("Habilité Code & Conduite") }}
          </div>
        </div>
      </div>
    </div>

    <!-- Formulaire de Modification Utilisateur -->
    <form @submit.prevent="saveUserProfile" class="space-y-4">
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <div>
          <label
            class="block text-xs font-semibold text-muted-foreground mb-1.5"
          >
            {{ $t("Prénom(s) *") }}
          </label>
          <input
            v-model="userForm.prenom"
            type="text"
            required
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition"
            :placeholder="$t('Ex : René')"
          />
        </div>

        <div>
          <label
            class="block text-xs font-semibold text-muted-foreground mb-1.5"
          >
            {{ $t("Nom de famille *") }}
          </label>
          <input
            v-model="userForm.nom"
            type="text"
            required
            class="w-full px-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition"
            :placeholder="$t('Ex : Makou')"
          />
        </div>

        <div>
          <label
            class="block text-xs font-semibold text-muted-foreground mb-1.5"
          >
            {{ $t("Numéro de Téléphone (WhatsApp) *") }}
          </label>
          <div class="relative">
            <Phone
              class="w-4 h-4 text-muted-foreground absolute left-3 top-2.5"
            />
            <input
              v-model="userForm.telephone"
              type="tel"
              required
              class="w-full pl-9 pr-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition"
              :placeholder="$t('Ex : 651727932')"
            />
          </div>
        </div>

        <div>
          <label
            class="block text-xs font-semibold text-muted-foreground mb-1.5"
          >
            {{ $t("Adresse Email") }}
          </label>
          <div class="relative">
            <Mail
              class="w-4 h-4 text-muted-foreground absolute left-3 top-2.5"
            />
            <input
              v-model="userForm.email"
              type="email"
              class="w-full pl-9 pr-3 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition"
              placeholder="contact@auto-ecole.com"
            />
          </div>
        </div>
      </div>

      <!-- Paramètres de Sécurité -->
      <div
        v-if="perms.canConfigurePin || perms.canChangePassword"
        class="pt-4 border-t border-border mt-4"
      >
        <h3
          class="text-xs font-bold uppercase text-muted-foreground tracking-wider mb-3 flex items-center gap-1.5"
        >
          <Lock class="w-3.5 h-3.5 text-brand" />
          {{
            perms.canConfigurePin
              ? $t("Sécurité du Compte & Code PIN Manager (Directeur)")
              : $t("Sécurité & Mot de passe de session")
          }}
        </h3>

        <div
          class="grid grid-cols-1 gap-4"
          :class="perms.canConfigurePin ? 'sm:grid-cols-3' : 'sm:grid-cols-2'"
        >
          <div v-if="perms.canConfigurePin">
            <label
              class="block text-xs font-semibold text-muted-foreground mb-1.5"
            >
              {{ $t("Code PIN Manager (4 chiffres)") }}
            </label>
            <div class="relative">
              <input
                v-model="userForm.code_pin_manager"
                :type="showPin ? 'text' : 'password'"
                maxlength="4"
                class="w-full pl-3 pr-9 py-2 rounded-xl bg-card border border-border text-foreground text-sm font-mono tracking-widest text-center focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition"
                placeholder="••••"
              />
              <button
                type="button"
                @click="showPin = !showPin"
                class="absolute right-2.5 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground transition cursor-pointer"
                :aria-label="showPin ? $t('Masquer') : $t('Afficher')"
              >
                <EyeOff v-if="showPin" class="w-4 h-4" />
                <Eye v-else class="w-4 h-4" />
              </button>
            </div>
            <p class="text-[10px] text-muted-foreground mt-1">
              {{ $t("Réservé au Directeur pour autoriser les dérogations au guichet.") }}
            </p>
          </div>

          <div v-if="perms.canChangePassword">
            <label
              class="block text-xs font-semibold text-muted-foreground mb-1.5"
            >
              {{ $t("Nouveau mot de passe") }}
            </label>
            <div class="relative">
              <input
                v-model="userForm.nouveau_mot_de_passe"
                :type="showNewPwd ? 'text' : 'password'"
                class="w-full pl-3 pr-9 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition"
                :placeholder="$t('Laisser vide si inchangé')"
              />
              <button
                type="button"
                @click="showNewPwd = !showNewPwd"
                class="absolute right-2.5 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground transition cursor-pointer"
                :aria-label="showNewPwd ? $t('Masquer') : $t('Afficher')"
              >
                <EyeOff v-if="showNewPwd" class="w-4 h-4" />
                <Eye v-else class="w-4 h-4" />
              </button>
            </div>
          </div>

          <div v-if="perms.canChangePassword">
            <label
              class="block text-xs font-semibold text-muted-foreground mb-1.5"
            >
              {{ $t("Confirmer le mot de passe") }}
            </label>
            <div class="relative">
              <input
                v-model="userForm.confirmer_mot_de_passe"
                :type="showConfirmPwd ? 'text' : 'password'"
                class="w-full pl-3 pr-9 py-2 rounded-xl bg-card border border-border text-foreground text-sm focus:ring-2 focus:ring-brand/40 focus:border-brand outline-none transition"
                :placeholder="$t('Répéter le mot de passe')"
              />
              <button
                type="button"
                @click="showConfirmPwd = !showConfirmPwd"
                class="absolute right-2.5 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground transition cursor-pointer"
                :aria-label="showConfirmPwd ? $t('Masquer') : $t('Afficher')"
              >
                <EyeOff v-if="showConfirmPwd" class="w-4 h-4" />
                <Eye v-else class="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>
      </div>

      <div class="flex justify-end pt-2">
        <button
          type="submit"
          :disabled="isSaving"
          class="inline-flex h-9 items-center gap-2 px-4 rounded-[4px] bg-brand hover:bg-brand-dark text-white font-semibold text-xs transition disabled:opacity-50 cursor-pointer"
        >
          <Save class="w-3.5 h-3.5" />
          <span>
            {{ isSaving ? $t("Enregistrement...") : $t("Enregistrer mon profil") }}
          </span>
        </button>
      </div>
    </form>
  </div>
</template>
