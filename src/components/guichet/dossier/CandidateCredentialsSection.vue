<script setup lang="ts">
import { ref, computed } from "vue";
import type { DossierDetailComplet } from "../../../types";
import { useAuthStore } from "../../../stores/authStore";
import { useLanguageStore } from "../../../stores/languageStore";
import { getPublicAppOrigin } from "../../../config/env";
import {
  KeyRound,
  Copy,
  Check,
  Globe,
  Eye,
  EyeOff,
} from "lucide-vue-next";

const props = defineProps<{
  detail: DossierDetailComplet;
}>();

const authStore = useAuthStore();
const languageStore = useLanguageStore();
const copiedField = ref<string | null>(null);
const showPassword = ref(true);

const portalUrl = computed(() => {
  const origin = getPublicAppOrigin();
  const slug =
    authStore.schoolSlug?.trim() ||
    authStore.currentSchool?.code_unique?.trim();
  return slug ? `${origin}/${slug}` : origin;
});

const passwordValue = computed(
  () => props.detail.candidat.code_acces_web?.trim() || "",
);

const copyText = async (key: string, text: string) => {
  if (!text) return;
  try {
    await navigator.clipboard.writeText(text);
    copiedField.value = key;
    setTimeout(() => {
      if (copiedField.value === key) copiedField.value = null;
    }, 1800);
  } catch {
    // ignore clipboard error
  }
};

const copyAllCredentials = () => {
  const fullName = `${props.detail.candidat.nom} ${props.detail.candidat.prenoms}`;
  const lines = [
    `${languageStore.t("Accès espace élève")} — ${fullName}`,
    `${languageStore.t("Portail")} : ${portalUrl.value}`,
    `${languageStore.t("N° Dossier")} : ${props.detail.dossier.numero_dossier}`,
    `WhatsApp : ${props.detail.candidat.telephone_whatsapp}`,
  ];
  if (passwordValue.value) {
    lines.push(`${languageStore.t("Mot de passe")} : ${passwordValue.value}`);
  }
  copyText("all", lines.join("\n"));
};
</script>

<template>
  <section class="p-4 sm:p-5 bg-muted/15">
    <div class="mb-2.5 flex items-center justify-between gap-2">
      <div class="flex items-center gap-1.5">
        <KeyRound class="h-3.5 w-3.5 text-brand" />
        <h3 class="text-xs font-semibold text-foreground">
          {{ $t("Identifiants d'accès plateforme élève") }}
        </h3>
      </div>
      <button
        type="button"
        @click="copyAllCredentials"
        class="inline-flex h-7 items-center gap-1.5 rounded-[4px] border border-border bg-card px-2 text-[11px] font-medium text-foreground hover:bg-muted transition cursor-pointer"
      >
        <Check
          v-if="copiedField === 'all'"
          class="h-3 w-3 text-emerald-600"
        />
        <Copy v-else class="h-3 w-3 text-muted-foreground" />
        <span>
          {{ copiedField === "all" ? $t("Copié") : $t("Copier les accès") }}
        </span>
      </button>
    </div>

    <div class="grid grid-cols-1 gap-2 sm:grid-cols-2">
      <!-- Portail -->
      <div
        class="flex items-center justify-between gap-2 rounded-[4px] border border-border bg-card px-2.5 py-2 min-w-0"
      >
        <div class="min-w-0">
          <div
            class="flex items-center gap-1 text-[10px] text-muted-foreground"
          >
            <Globe class="h-3 w-3 shrink-0" />
            <span>{{ $t("Portail web") }}</span>
          </div>
          <div
            class="truncate font-mono text-[11px] font-medium text-foreground mt-0.5"
            :title="portalUrl"
          >
            {{ portalUrl }}
          </div>
        </div>
        <button
          type="button"
          @click="copyText('portal', portalUrl)"
          class="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground hover:bg-muted hover:text-foreground transition cursor-pointer"
          :title="$t('Copier le lien')"
        >
          <Check
            v-if="copiedField === 'portal'"
            class="h-3 w-3 text-emerald-600"
          />
          <Copy v-else class="h-3 w-3" />
        </button>
      </div>

      <!-- Mot de passe -->
      <div
        class="flex items-center justify-between gap-2 rounded-[4px] border border-border bg-card px-2.5 py-2 min-w-0"
      >
        <div class="min-w-0">
          <div class="text-[10px] text-muted-foreground">
            {{ $t("Mot de passe") }}
          </div>
          <div
            class="truncate font-mono text-[11px] font-semibold text-foreground mt-0.5"
          >
            {{
              passwordValue
                ? showPassword
                  ? passwordValue
                  : "••••••"
                : $t("Non défini")
            }}
          </div>
        </div>
        <div class="flex items-center gap-0.5 shrink-0">
          <button
            v-if="passwordValue"
            type="button"
            @click="showPassword = !showPassword"
            class="inline-flex h-6 w-6 items-center justify-center rounded text-muted-foreground hover:bg-muted hover:text-foreground transition cursor-pointer"
            :title="showPassword ? $t('Masquer') : $t('Afficher')"
          >
            <EyeOff v-if="showPassword" class="h-3 w-3" />
            <Eye v-else class="h-3 w-3" />
          </button>
          <button
            v-if="passwordValue"
            type="button"
            @click="copyText('pwd', passwordValue)"
            class="inline-flex h-6 w-6 items-center justify-center rounded text-muted-foreground hover:bg-muted hover:text-foreground transition cursor-pointer"
            :title="$t('Copier')"
          >
            <Check
              v-if="copiedField === 'pwd'"
              class="h-3 w-3 text-emerald-600"
            />
            <Copy v-else class="h-3 w-3" />
          </button>
        </div>
      </div>

      <!-- N° Dossier -->
      <div
        class="flex items-center justify-between gap-2 rounded-[4px] border border-border bg-card px-2.5 py-2 min-w-0"
      >
        <div class="min-w-0">
          <div class="text-[10px] text-muted-foreground">
            {{ $t("N° de dossier (Identifiant)") }}
          </div>
          <div
            class="truncate font-mono text-[11px] font-semibold text-brand-dark mt-0.5"
          >
            {{ detail.dossier.numero_dossier }}
          </div>
        </div>
        <button
          type="button"
          @click="copyText('dossier', detail.dossier.numero_dossier)"
          class="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground hover:bg-muted hover:text-foreground transition cursor-pointer"
          :title="$t('Copier')"
        >
          <Check
            v-if="copiedField === 'dossier'"
            class="h-3 w-3 text-emerald-600"
          />
          <Copy v-else class="h-3 w-3" />
        </button>
      </div>

      <!-- WhatsApp -->
      <div
        class="flex items-center justify-between gap-2 rounded-[4px] border border-border bg-card px-2.5 py-2 min-w-0"
      >
        <div class="min-w-0">
          <div class="text-[10px] text-muted-foreground">
            {{ $t("WhatsApp (Identifiant)") }}
          </div>
          <div
            class="truncate font-mono text-[11px] font-semibold text-foreground mt-0.5"
          >
            {{ detail.candidat.telephone_whatsapp || "—" }}
          </div>
        </div>
        <button
          type="button"
          @click="copyText('phone', detail.candidat.telephone_whatsapp)"
          class="inline-flex h-6 w-6 shrink-0 items-center justify-center rounded text-muted-foreground hover:bg-muted hover:text-foreground transition cursor-pointer"
          :title="$t('Copier')"
        >
          <Check
            v-if="copiedField === 'phone'"
            class="h-3 w-3 text-emerald-600"
          />
          <Copy v-else class="h-3 w-3" />
        </button>
      </div>
    </div>
  </section>
</template>
