<script setup>
import { computed, ref, useId } from 'vue'

const props = defineProps({ module: { type: String, required: true } })
const open = ref(false)
const visible = ref(true)
const titleId = useId()

const bankExamples = [
  {
    title: 'Movimiento normal',
    text: 'Si hiciste una transferencia para pagar el supermercado, elige Movimiento normal y selecciona la categoría y el elemento del gasto.'
  },
  {
    title: 'Cuota de financiamiento',
    text: 'Si la transferencia pagó una cuota de la lavadora, elige Cuota de financiamiento y selecciona la compra que tiene saldo pendiente en la casa vinculada al teléfono. Al confirmar se registra la cuota y su gasto.'
  }
]

const guides = {
  inicio: {
    title: 'Resumen',
    intro: 'Elige una casa en la barra superior y un mes en la pantalla para ver cómo van sus ingresos y gastos.',
    examples: [
      { title: 'Lo registrado y lo previsto', text: 'Si pagaste 80 € de luz, ese pago aparece en los gastos registrados. Si calculas que pagarás 90 € el mes que viene, pon ese importe en Presupuestos.' }
    ]
  },
  movimientos: {
    title: 'Movimientos',
    intro: 'Usa Registrar movimiento para anotar dinero que ya entró o salió de la casa. Indica el importe, la fecha, la categoría y el elemento.',
    examples: [
      { title: 'Anota una compra o un cobro', text: 'La compra del supermercado es un gasto y el sueldo que ya cobraste es un ingreso.' }
    ]
  },
  presupuestos: {
    title: 'Presupuestos',
    intro: 'Elige un mes para planificar lo que esperas cobrar, gastar o ahorrar. Puedes fijar límites por categoría para compararlos con tus gastos registrados.',
    examples: [
      { title: 'Pon un límite para la comida', text: 'Si quieres gastar hasta 250 € en comida este mes, usa Añadir límite. Si ya registraste 160 € en esa categoría, verás cuánto llevas gastado frente al límite.' }
    ]
  },
  prestamos: {
    title: 'Préstamos otorgados',
    intro: 'Usa este módulo cuando tú le prestas dinero a alguien. Aquí puedes ver cuánto te debe y anotar lo que te devuelve.',
    examples: [
      { title: 'Registra una devolución parcial', text: 'Si prestaste 100 € y te devolvieron 30 €, registra un abono de 30 €. Quedarán 70 € pendientes.' }
    ]
  },
  deudas: {
    title: 'Deudas',
    intro: 'Usa este módulo para seguir el dinero que tú debes. En Registrar deuda puedes anotar un saldo que ya tenías pendiente.',
    examples: [
      { title: 'Anota un pago', text: 'Si le debías 100 € a alguien y le pagaste 40 €, registra un abono de 40 € desde la deuda. Quedarán 60 € pendientes y el pago quedará registrado como gasto.' }
    ]
  },
  financiamientos: {
    title: 'Créditos y financiamientos',
    intro: 'Aquí puedes seguir las compras o servicios que pagas a plazos.',
    examples: [
      { title: 'Registra una compra a plazos', text: 'Si compraste una lavadora financiada, usa Nuevo financiamiento. Cada vez que pagues una cuota, anótala con Registrar pago o confírmala desde Bancos si ya tienes el SMS de esa operación pendiente.' }
    ]
  },
  bancos: {
    title: 'Bancos',
    intro: 'Para recibir operaciones por SMS, instala la aplicación Android y vincula el teléfono a la casa. En la web, elige esa casa arriba y revisa sus operaciones antes de registrarlas.',
    examples: bankExamples
  },
  'confirmar-banco': {
    title: 'Confirmar operación bancaria',
    intro: 'Selecciona el tipo de registro según el motivo de la operación. Revisa la casa, el importe y la fecha antes de confirmar.',
    examples: bankExamples
  },
  casas: {
    title: 'Casas',
    intro: 'Organiza las finanzas de cada vivienda por separado. En Configurar encontrarás sus datos y, si tienes permiso, podrás invitar a otras personas.',
    examples: [
      { title: 'Cambia de vivienda', text: 'Si llevas las cuentas de dos viviendas, usa Nueva casa para añadir otra y cambia entre ellas desde el selector de la barra superior.' }
    ]
  },
  invitaciones: {
    title: 'Invitaciones',
    intro: 'Aquí encontrarás las invitaciones que te enviaron para compartir una casa.',
    examples: [
      { title: 'Accede a una casa compartida', text: 'Si alguien te invitó a su casa, pulsa Aceptar y búscala en el selector de la barra superior.' }
    ]
  },
  nomencladores: {
    title: 'Nomencladores',
    intro: 'Aquí puedes organizar las categorías y los elementos que usas para clasificar tus ingresos y gastos. También puedes consultar las listas de monedas y países.',
    examples: [
      { title: 'Añade un gasto de veterinario', text: 'En Gastos, busca la categoría que usas para mascotas y pulsa Añadir elemento. Escribe Veterinario para poder elegirlo al registrar un gasto.' }
    ]
  },
  admin: {
    title: 'Administración',
    intro: 'Desde Usuarios y roles puedes consultar el rol y el estado de cada cuenta y gestionar si puede iniciar sesión.',
    examples: [
      { title: 'Activa una cuenta nueva', text: 'Si alguien acaba de registrarse, busca su cuenta en la lista y pulsa Activar para darle acceso a la aplicación.' }
    ]
  }
}

const guide = computed(() => guides[props.module])
</script>

<template>
  <template v-if="guide">
    <div v-if="visible" :class="{ 'floating-help': module !== 'confirmar-banco' }">
      <q-btn outline no-caps color="primary" icon="help_outline" label="Ayuda"
        class="module-help-button" aria-haspopup="dialog" :aria-label="`Ayuda sobre ${guide.title}`" @click="open = true" />
      <q-btn v-if="module !== 'confirmar-banco'" round dense unelevated icon="close" class="dismiss-help" aria-label="Ocultar botón de ayuda" @click="visible = false" />
    </div>
    <q-dialog v-model="open" :aria-labelledby="titleId">
      <q-card class="module-help-card">
        <q-card-section class="module-help-intro">
          <h2 :id="titleId">{{ guide.title }}</h2>
          <p>{{ guide.intro }}</p>
        </q-card-section>
        <q-card-section class="module-help-examples">
          <div v-for="example in guide.examples" :key="example.title">
            <h3>{{ example.title }}</h3>
            <p>{{ example.text }}</p>
          </div>
        </q-card-section>
        <q-card-actions align="right" class="module-help-actions">
          <q-btn v-close-popup flat no-caps color="primary" label="Cerrar ayuda" autofocus />
        </q-card-actions>
      </q-card>
    </q-dialog>
  </template>
</template>

<style>
.module-title-row { display: flex; align-items: center; gap: 8px 14px; flex-wrap: wrap; }
</style>

<style scoped>
.module-help-button { border-radius: 8px; min-height: 44px; }
.floating-help { position: fixed; left: 20px; bottom: 20px; z-index: 1001; }
.floating-help .module-help-button { background: #fff !important; border-radius: 24px; padding: 0 17px; box-shadow: 0 4px 16px #173f5e26; }
.dismiss-help { position: absolute; top: -9px; right: -9px; width: 24px; height: 24px; min-height: 24px; background: #fff; color: #40566c; box-shadow: 0 2px 8px #173f5e26; font-size: 9px; }
@media (max-width: 1200px) { .floating-help { bottom: calc(78px + env(safe-area-inset-bottom)); left: 14px; } }
.module-help-card { width: 480px; border-radius: 14px; color: #24354a; }
.module-help-intro, .module-help-examples { padding: 20px; }
.module-help-intro h2 { margin: 0 0 8px; font-size: 22px; line-height: 1.3; }
.module-help-card p { margin: 0; font-size: 14px; line-height: 1.55; }
.module-help-examples { display: grid; gap: 16px; background: #eef5fa; }
.module-help-examples h3 { margin: 0 0 4px; font-size: 15px; font-weight: 700; line-height: 1.4; }
.module-help-actions { padding: 8px 12px; }
</style>
