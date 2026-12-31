<script setup lang="ts">
import { ref, computed, watch } from 'vue';
import { useAuthStore } from '../../stores/authStore';
import { useGuichetStore } from '../../stores/guichetStore';
import { generateQrDataUrl, downloadQrCode } from '../../utils/qrGenerator';
import { generateSchoolSlug } from '../../services/authBackendService';
import { getPublicAppOrigin } from '../../config/env';
import { 
  X, Download, Copy, CheckCircle2, Share2, Printer, 
  QrCode, Loader2, Globe 
} from 'lucide-vue-next';

interface Props {
  isOpen: boolean;
}

const props = defineProps<Props>();
const emit = defineEmits<{
  (e: 'close'): void;
}>();

const authStore = useAuthStore();
const guichetStore = useGuichetStore();

// Code unique 100% dynamique (issu de l'auto-école active ou généré depuis son nom)
const displaySchoolSlug = computed(() => {
  if (authStore.currentSchool?.code_unique) {
    return authStore.currentSchool.code_unique;
  }
  if (authStore.currentSchool?.nom_commercial) {
    return generateSchoolSlug(authStore.currentSchool.nom_commercial);
  }
  return 'auto-ecole';
});

const webPortalUrl = computed(() => {
  const slug = displaySchoolSlug.value;
  const base = getPublicAppOrigin();
  return base ? `${base}/${slug}` : `/${slug}`;
});

const qrDataUrl = ref<string>('');
const isGenerating = ref(false);
const isCopied = ref(false);

const loadQrCode = async () => {
  if (!webPortalUrl.value) return;
  isGenerating.value = true;
  try {
    qrDataUrl.value = await generateQrDataUrl(webPortalUrl.value, {
      width: 360,
      margin: 2,
      darkColor: '#0f172a',
      lightColor: '#ffffff',
    });
  } catch (err) {
    console.error('Erreur génération QR code unique:', err);
  } finally {
    isGenerating.value = false;
  }
};

watch(
  () => [props.isOpen, webPortalUrl.value],
  ([open]) => {
    if (open) {
      loadQrCode();
    }
  },
  { immediate: true }
);

const handleCopy = async () => {
  if (!webPortalUrl.value) return;
  try {
    await navigator.clipboard.writeText(webPortalUrl.value);
    isCopied.value = true;
    guichetStore.showToast('Lien web unique copié dans le presse-papiers !', 'success');
    setTimeout(() => {
      isCopied.value = false;
    }, 2500);
  } catch {
    isCopied.value = true;
    setTimeout(() => {
      isCopied.value = false;
    }, 2500);
  }
};

const handleDownload = () => {
  if (!qrDataUrl.value) return;
  const schoolSlug = authStore.currentSchool?.code_unique || 'autoecole';
  downloadQrCode(qrDataUrl.value, `qrcode-portail-web-${schoolSlug}.png`);
  guichetStore.showToast('QR Code d\'accès web téléchargé !', 'success');
};

const handlePrint = () => {
  if (!qrDataUrl.value) return;
  const printWindow = window.open('', '_blank');
  if (!printWindow) return;

  printWindow.document.write(`
    <!DOCTYPE html>
    <html lang="fr">
    <head>
      <meta charset="UTF-8">
      <title>QR Code - Portail Web ${authStore.schoolName}</title>
      <style>
        body {
          font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, sans-serif;
          margin: 0;
          padding: 40px;
          display: flex;
          flex-direction: column;
          align-items: center;
          justify-content: center;
          text-align: center;
          color: #0f172a;
        }
        .card {
          border: 2px dashed #059669;
          border-radius: 20px;
          padding: 30px;
          max-width: 420px;
          margin: 0 auto;
        }
        h1 {
          font-size: 22px;
          margin: 0 0 6px 0;
          color: #064e3b;
        }
        p.school {
          font-size: 13px;
          font-weight: 700;
          color: #64748b;
          margin: 0 0 18px 0;
          text-transform: uppercase;
          letter-spacing: 0.05em;
        }
        .qr-wrapper {
          background: #ffffff;
          padding: 16px;
          border-radius: 16px;
          display: inline-block;
          box-shadow: 0 4px 12px rgba(0,0,0,0.08);
        }
        img {
          width: 280px;
          height: 280px;
          display: block;
        }
        .instruction {
          margin-top: 20px;
          font-size: 14px;
          line-height: 1.5;
          color: #334155;
        }
        .instruction strong {
          color: #059669;
        }
        .url {
          margin-top: 12px;
          font-family: monospace;
          font-size: 12px;
          font-weight: 600;
          color: #064e3b;
          word-break: break-all;
        }
      </style>
    </head>
    <body>
      <div class="card">
        <p class="school">${authStore.schoolName}</p>
        <h1>Portail Web & Accès Mobile</h1>
        <div class="qr-wrapper">
          <img src="${qrDataUrl.value}" alt="QR Code Portail Web" />
        </div>
        <p class="instruction">
          <strong>Scannez ce QR Code</strong> avec l'appareil photo de votre smartphone pour accéder à la plateforme de l'auto-école (Connexion élèves, moniteurs et inscriptions).
        </p>
        <p class="url">${webPortalUrl.value}</p>
      </div>
      <script>
        window.onload = function() {
          window.print();
        };
      <\/script>
    </body>
    </html>
  `);
  printWindow.document.close();
};

const handleShareWhatsApp = () => {
  const text = encodeURIComponent(
    `Bonjour ! Voici l'accès officiel au portail web de ${authStore.schoolName} :\n${webPortalUrl.value}\n\nScannez le QR Code ou cliquez sur ce lien pour vous connecter.`
  );
  window.open(`https://wa.me/?text=${text}`, '_blank');
};
</script>

<template>
  <div
    v-if="isOpen"
    class="fixed inset-0 z-50 flex items-end sm:items-center justify-center p-0 sm:p-4 bg-black/50 backdrop-blur-xs select-none"
    @click.self="emit('close')"
  >
    <div
      class="relative w-full sm:max-w-xl overflow-hidden rounded-t-2xl sm:rounded-[4px] border-t sm:border border-border bg-card pb-safe sm:pb-0 text-foreground"
    >
      <!-- En-tête compact -->
      <div class="flex items-center justify-between border-b border-border bg-card px-4 py-3">
        <div class="flex items-center gap-2.5 min-w-0">
          <div class="flex h-8 w-8 items-center justify-center rounded-[4px] border border-border bg-muted/40 text-brand shrink-0">
            <QrCode class="h-4 w-4" />
          </div>
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <h3 class="text-xs sm:text-sm font-semibold text-foreground truncate">
                {{ $t("Accès Web & QR Code") }}
              </h3>
              <span class="rounded-[3px] border border-border bg-muted px-1.5 py-0.5 font-mono text-[10px] font-medium text-muted-foreground">
                /{{ displaySchoolSlug }}
              </span>
            </div>
            <p class="text-[11px] text-muted-foreground truncate">
              {{ authStore.schoolName }} · {{ $t("Portail unique élèves, moniteurs et personnel") }}
            </p>
          </div>
        </div>

        <button
          type="button"
          @click="emit('close')"
          class="rounded-[4px] p-1.5 text-muted-foreground hover:bg-muted hover:text-foreground transition cursor-pointer shrink-0"
          aria-label="Fermer"
        >
          <X class="h-4 w-4" />
        </button>
      </div>

      <!-- Corps structuré en 2 colonnes compactes -->
      <div class="p-4 sm:p-5 grid grid-cols-1 sm:grid-cols-12 gap-4 items-center">
        <!-- Colonne gauche : QR Code net -->
        <div class="sm:col-span-5 flex flex-col items-center">
          <div class="flex h-44 w-44 items-center justify-center rounded-[4px] border border-border bg-white p-2.5">
            <img
              v-if="qrDataUrl"
              :src="qrDataUrl"
              alt="QR Code d'accès au portail web"
              class="h-full w-full object-contain select-none"
            />
            <div v-else class="flex flex-col items-center gap-1.5 text-muted-foreground">
              <Loader2 class="h-4 w-4 animate-spin text-brand" />
              <span class="text-[11px]">Génération...</span>
            </div>
          </div>
          <span class="mt-2 text-[10.5px] text-muted-foreground text-center">
            {{ $t("Scanner avec l'appareil photo mobile") }}
          </span>
        </div>

        <!-- Colonne droite : Environnement, Lien et Actions -->
        <div class="sm:col-span-7 space-y-3 min-w-0">
          <!-- Libellé du lien -->
          <div class="flex items-center justify-between gap-2">
            <span class="text-[11px] font-medium text-muted-foreground flex items-center gap-1.5">
              <Globe class="h-3.5 w-3.5 text-brand" />
              <span>{{ $t("Lien d'accès unique") }}</span>
            </span>
          </div>

          <!-- Champ URL copiable -->
          <div class="flex items-center gap-1.5">
            <input
              type="text"
              readonly
              :value="webPortalUrl"
              class="h-8 min-w-0 flex-1 select-all rounded-[4px] border border-border bg-background px-2.5 font-mono text-[11px] text-foreground focus:outline-none focus:border-brand"
            />
            <button
              type="button"
              @click="handleCopy"
              class="inline-flex h-8 items-center gap-1 rounded-[4px] border border-border bg-card px-2.5 text-[11px] font-medium text-foreground transition hover:bg-muted shrink-0 cursor-pointer"
            >
              <CheckCircle2 v-if="isCopied" class="h-3.5 w-3.5 text-brand" />
              <Copy v-else class="h-3.5 w-3.5 text-muted-foreground" />
              <span>{{ isCopied ? $t('Copié') : $t('Copier') }}</span>
            </button>
          </div>

          <p class="text-[11px] text-muted-foreground leading-relaxed">
            {{ $t("Partagez ce lien ou ce QR Code aux élèves, moniteurs et secrétaires pour accéder directement à l'espace de votre auto-école.") }}
          </p>

          <!-- Barre d'actions compacte -->
          <div class="grid grid-cols-3 gap-1.5 pt-1">
            <button
              type="button"
              @click="handleDownload"
              class="inline-flex h-8 items-center justify-center gap-1.5 rounded-[4px] border border-border bg-background px-2 text-[11px] font-medium text-foreground transition hover:bg-muted cursor-pointer"
            >
              <Download class="h-3.5 w-3.5 text-brand" />
              <span>PNG</span>
            </button>

            <button
              type="button"
              @click="handlePrint"
              class="inline-flex h-8 items-center justify-center gap-1.5 rounded-[4px] border border-border bg-background px-2 text-[11px] font-medium text-foreground transition hover:bg-muted cursor-pointer"
            >
              <Printer class="h-3.5 w-3.5 text-muted-foreground" />
              <span>{{ $t("Imprimer") }}</span>
            </button>

            <button
              type="button"
              @click="handleShareWhatsApp"
              class="inline-flex h-8 items-center justify-center gap-1.5 rounded-[4px] bg-brand px-2 text-[11px] font-semibold text-white transition hover:bg-brand-dark cursor-pointer"
            >
              <Share2 class="h-3.5 w-3.5" />
              <span>WhatsApp</span>
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
