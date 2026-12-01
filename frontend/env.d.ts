/// <reference types="vite/client" />

// customizable assets, resolved to the instance's file or its `.example.svg` in vite.config.ts
declare module '@/assets/logo' {
  const src: string
  export default src
}
declare module '@/assets/default_cover' {
  const src: string
  export default src
}
declare module '@/assets/default_artist_picture' {
  const src: string
  export default src
}
declare module '@/assets/default_user_avatar' {
  const src: string
  export default src
}

// js (and not ts) module, needs this line to avoid lint errors
declare module '@energiency/chartjs-plugin-piechart-outlabels'
