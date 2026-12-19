import { createApp } from 'vue'
import { Quasar } from 'quasar'
import 'quasar/src/css/index.sass'
import '@quasar/extras/material-icons/material-icons.css'
import App from './App.vue'

createApp(App).use(Quasar, {
  config: { brand: { primary: '#0756a3', secondary: '#007fae', accent: '#00aee8' } }
}).mount('#app')
