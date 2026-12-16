import { createApp } from 'vue'
import { Quasar } from 'quasar'
import 'quasar/src/css/index.sass'
import '@quasar/extras/material-icons/material-icons.css'
import App from './App.vue'

createApp(App).use(Quasar, {
  config: { brand: { primary: '#0755a2', secondary: '#007d9f', accent: '#00a6d6' } }
}).mount('#app')
