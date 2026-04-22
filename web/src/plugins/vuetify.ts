/**
 * plugins/vuetify.ts
 *
 * Framework documentation: https://vuetifyjs.com`
 */

// Styles
import '@mdi/font/css/materialdesignicons.css'
import 'vuetify/styles'

// Composables
import { createVuetify } from 'vuetify'

// https://vuetifyjs.com/en/introduction/why-vuetify/#feature-guides
export default createVuetify({
  theme: {
    defaultTheme: 'dark',
    themes: {
      light: {
        dark: false,
        colors: {
          primary: '#C3334A', // Topaz Red
          accent: '#DFB16D',  // Topaz Gold
          background: '#F5F5F7',
          surface: '#FFFFFF',
        },
      },
      dark: {
        dark: true,
        colors: {
          primary: '#C3334A', // Topaz Red
          accent: '#DFB16D',  // Topaz Gold
          background: '#0F0F12',
          surface: '#1E1E22',
        },
      },
    },
  },
})
