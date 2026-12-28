<script setup lang="ts">
import { ref, computed } from "vue";
import { useAuthStore } from "../../stores/authStore";
import { useLanguageStore } from "../../stores/languageStore";
import { getMobilePrimaryTabs } from "./mobileNavConfig";
import MobileNavDrawerSheet from "./MobileNavDrawerSheet.vue";
import { Menu, Plus } from "lucide-vue-next";

const authStore = useAuthStore();
const languageStore = useLanguageStore();
const isDrawerOpen = ref(false);

const t = (txt: string) => languageStore.t(txt);

const primaryTabs = computed(() =>
  getMobilePrimaryTabs(authStore.currentRole).map((tab) => ({
    ...tab,
    label: t(tab.label),
  })),
);

const isPwaRole = computed(
  () => authStore.currentRole === "eleve" || authStore.currentRole === "moniteur",
);

const leftTabs = computed(() => primaryTabs.value.slice(0, 2));
const rightTabs = computed(() =>
  isPwaRole.value
    ? primaryTabs.value.slice(2, 3)
    : primaryTabs.value.slice(2),
);

const centerAction = computed(() => {
  if (authStore.currentRole === "eleve") {
    return { id: "reservation", title: t("Réserver une leçon") };
  }
  if (authStore.currentRole === "moniteur") {
    return { id: "livret", title: t("Émarger une leçon") };
  }
  return null;
});

const isOverflowSectionActive = computed(() => {
  return !primaryTabs.value.some((tab) => tab.id === authStore.activeSection);
});

const selectTab = (sectionId: string) => {
  if (!authStore.isModuleEnabled(sectionId)) {
    return;
  }
  authStore.setActiveSection(sectionId);
};
</script>

<template>
  <nav
    v-if="primaryTabs.length > 0"
    aria-label="Navigation mobile"
    class="shrink-0 md:hidden w-full bg-card border-t border-border pb-safe select-none z-30"
  >
    <!-- Barre style Image 2 : 2 onglets + bouton central '+' + onglet + Menu -->
    <div class="grid grid-cols-5 items-center h-[56px] px-1">
      <button
        v-for="tab in leftTabs"
        :key="tab.id"
        type="button"
        @click="selectTab(tab.id)"
        class="relative flex flex-col items-center justify-center gap-0.5 px-1 text-[10px] transition focus:outline-none"
        :class="[
          !authStore.isModuleEnabled(tab.id)
            ? 'opacity-40 text-muted-foreground'
            : authStore.activeSection === tab.id
              ? 'text-brand font-semibold'
              : 'text-muted-foreground font-medium',
        ]"
      >
        <component
          :is="tab.icon"
          class="w-[17px] h-[17px] shrink-0"
          :stroke-width="authStore.activeSection === tab.id ? 2.1 : 1.7"
        />
        <span class="truncate max-w-full leading-tight tracking-tight">{{
          tab.label
        }}</span>
      </button>

      <!-- Bouton central rond '+' (PWA Candidat / Moniteur) -->
      <div v-if="centerAction" class="flex items-center justify-center">
        <button
          type="button"
          @click="selectTab(centerAction.id)"
          :title="centerAction.title"
          :aria-label="centerAction.title"
          class="-mt-5 flex h-11 w-11 items-center justify-center rounded-full bg-brand text-white border-4 border-background transition hover:bg-brand-dark active:scale-95 focus:outline-none"
        >
          <Plus class="w-5 h-5" :stroke-width="2.25" />
        </button>
      </div>

      <button
        v-for="tab in rightTabs"
        :key="tab.id"
        type="button"
        @click="selectTab(tab.id)"
        class="relative flex flex-col items-center justify-center gap-0.5 px-1 text-[10px] transition focus:outline-none"
        :class="[
          !authStore.isModuleEnabled(tab.id)
            ? 'opacity-40 text-muted-foreground'
            : authStore.activeSection === tab.id
              ? 'text-brand font-semibold'
              : 'text-muted-foreground font-medium',
        ]"
      >
        <component
          :is="tab.icon"
          class="w-[17px] h-[17px] shrink-0"
          :stroke-width="authStore.activeSection === tab.id ? 2.1 : 1.7"
        />
        <span class="truncate max-w-full leading-tight tracking-tight">{{
          tab.label
        }}</span>
      </button>

      <!-- Bouton Menu complet (Sheet tiroir) -->
      <button
        type="button"
        @click="isDrawerOpen = true"
        class="relative flex flex-col items-center justify-center gap-0.5 px-1 text-[10px] transition focus:outline-none"
        :class="
          isDrawerOpen || isOverflowSectionActive
            ? 'text-brand font-semibold'
            : 'text-muted-foreground font-medium'
        "
      >
        <Menu
          class="w-[17px] h-[17px] shrink-0"
          :stroke-width="isDrawerOpen || isOverflowSectionActive ? 2.1 : 1.7"
        />
        <span class="truncate max-w-full leading-tight tracking-tight">{{
          t("Menu")
        }}</span>
      </button>
    </div>

    <MobileNavDrawerSheet
      :is-open="isDrawerOpen"
      @close="isDrawerOpen = false"
      @select-section="selectTab"
    />
  </nav>
</template>
