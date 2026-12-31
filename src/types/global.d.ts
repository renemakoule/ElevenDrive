import 'vue';
export {};

declare module 'vue' {
  interface ComponentCustomProperties {
    $t: (text: string) => string;
    $td: (text: string) => string;
  }
}
