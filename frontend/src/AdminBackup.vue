<script setup>
import { dismissNotice } from './dismissNotice.js'
import { ref } from 'vue'

const props = defineProps({ download: { type: Function, required: true }, restore: { type: Function, default: null } })
const file = ref(null), confirmation = ref(false), confirmedIdle = ref(false), busy = ref(false), error = ref(''), notice = ref('')
async function saveBackup() {
  busy.value = true; error.value = ''; notice.value = ''
  try { await props.download(); notice.value = 'Descarga solicitada. Revisa las descargas de este dispositivo.' }
  catch (e) { error.value = e.message || 'No se pudo descargar la salva.' }
  finally { busy.value = false }
}
function requestRestore() {
  error.value = ''; notice.value = ''; confirmedIdle.value = false
  if (file.value?.size > 256 * 1024 * 1024) { error.value = 'La salva supera el límite de 256 MiB.'; return }
  if (file.value && props.restore) confirmation.value = true
}
async function restoreBackup() {
  if (!file.value || busy.value || !props.restore || !confirmedIdle.value) return
  busy.value = true; error.value = ''; notice.value = ''
  try { await props.restore(file.value); confirmation.value = false; file.value = null; notice.value = 'Restauración completada.' }
  catch (e) { confirmation.value = false; error.value = e.message || 'No se pudo restaurar la salva.' }
  finally { busy.value = false }
}
dismissNotice(notice)
</script>

<template>
  <section class="backup" aria-labelledby="backup-title">
    <Teleport to="#module-heading-target"><div><h1 id="backup-title">Salvas y restauración</h1><p>Protege la información de todas las casas con una copia de seguridad.</p></div></Teleport>
    <q-banner v-if="error" class="error" role="alert" rounded>{{ error }}</q-banner>
    <q-banner v-if="notice" class="success" role="status" rounded>{{ notice }}</q-banner>
    <div class="cards">
      <article><div class="card-head"><span class="card-icon"><q-icon name="cloud_download" size="24px" /></span><div><span class="eyebrow">COPIA DE SEGURIDAD</span><h2>Descargar salva</h2><p>Guarda una copia de la base de datos en este dispositivo.</p></div></div><div class="detail"><q-icon name="lock_outline" size="20px" /><p>Contiene datos sensibles. Guárdala en un lugar seguro. No incluye roles, propietarios ni permisos de PostgreSQL y admite hasta 256 MiB.</p></div><q-btn unelevated no-caps color="primary" icon="download" label="Descargar salva" :loading="busy" @click="saveBackup" /></article>
      <article><div class="card-head"><span class="card-icon restore-icon"><q-icon name="restore" size="24px" /></span><div><span class="eyebrow">RECUPERACIÓN</span><h2>Restaurar salva</h2><p v-if="restore">Selecciona una copia de confianza guardada en este dispositivo.</p><p v-else>La restauración todavía no está disponible.</p></div></div><div class="detail warning"><q-icon name="warning_amber" size="20px" /><p>La restauración reemplaza los datos actuales de todas las casas.</p></div><q-file v-model="file" outlined clearable label="Archivo de salva" :disable="busy || !restore" /><q-btn unelevated no-caps color="negative" icon="restore" label="Restaurar" :disable="!file || busy || !restore" @click="requestRestore" /></article>
    </div>
    <q-dialog v-model="confirmation" :persistent="busy"><q-card class="dialog"><q-card-section><h2>Confirmar restauración</h2><p>Se reemplazarán los datos actuales de todas las casas. Los cambios posteriores a la salva se perderán. Usa únicamente una salva de confianza. La aplicación se recargará y podría pedirte que inicies sesión de nuevo.</p><p><strong>Archivo:</strong> {{ file?.name }}</p><q-checkbox v-model="confirmedIdle" label="He comprobado que nadie está escribiendo datos y acepto reemplazar la base completa." :disable="busy" /></q-card-section><q-card-actions align="right"><q-btn flat no-caps label="Cancelar" :disable="busy" v-close-popup /><q-btn unelevated no-caps color="negative" label="Restaurar base de datos" :disable="!confirmedIdle" :loading="busy" @click="restoreBackup" /></q-card-actions></q-card></q-dialog>
  </section>
</template>

<style scoped>
.backup{color:#24354a;max-width:1100px}.sr-only{position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0}.backup h2{font-size:19px;line-height:1.3;margin:3px 0}.backup p{color:#53677c;font-size:14px;line-height:1.55;margin:6px 0}.intro p{font-size:15px}.cards{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:20px;margin-top:22px}.cards article{min-width:0;background:#fff;border:1px solid #e1e9f0;border-radius:18px;padding:24px;display:flex;flex-direction:column;gap:18px;box-shadow:0 8px 24px rgba(30,55,80,.05)}.card-head{display:flex;align-items:flex-start;gap:14px}.card-icon{display:grid;place-items:center;flex:none;width:48px;height:48px;border-radius:14px;background:#e9f2ff;color:#2864a5}.restore-icon{background:#fff2e9;color:#a65b29}.eyebrow{font-size:11px;font-weight:700;letter-spacing:.08em;color:#62768b}.detail{display:flex;align-items:flex-start;gap:10px;padding:12px 14px;border-radius:12px;background:#f2f6fa;color:#496984}.detail p{margin:0;font-size:13px}.warning{background:#fff7ed;color:#a66320}.cards article>.q-btn{align-self:flex-start;margin-top:auto}.error{background:#fff0f0;color:#a53535;margin-top:16px}.success{background:#eaf9f1;color:#287954;margin-top:16px}.dialog{width:500px;max-width:95vw;border-radius:16px}.dialog h2{font-size:20px}.dialog p{margin-top:12px}@media(max-width:750px){.cards{grid-template-columns:1fr}.cards article{padding:20px}}
</style>

