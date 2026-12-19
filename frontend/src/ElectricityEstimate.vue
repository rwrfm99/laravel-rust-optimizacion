<script setup>
import { computed, ref } from 'vue'
import { estimateMonthlyConsumption, estimateMonthlyCost } from './electricity.js'
const props = defineProps({ house: { type: Object, required: true } })
const price = ref(''), fixed = ref('')
const parse = value => value === '' || value == null ? null : Number(String(value).replace(',', '.'))
const monthlyKwh = computed(() => estimateMonthlyConsumption(props.house.country_code, props.house.occupants))
const rate = computed(() => parse(price.value))
const fixedCharge = computed(() => parse(fixed.value))
const result = computed(() => rate.value == null ? null : estimateMonthlyCost(monthlyKwh.value, rate.value, fixedCharge.value ?? 0))
const number = value => value.toLocaleString('es-ES', { maximumFractionDigits: 2, minimumFractionDigits: 2 })
</script>

<template>
  <section class="estimate-card" aria-labelledby="estimate-title"><div class="estimate-title"><div class="estimate-icon"><q-icon name="bolt" size="23px" /></div><div><h2 id="estimate-title">Estimación de electricidad</h2><p>Una referencia mensual para planificar; no es una factura.</p></div></div>
    <template v-if="monthlyKwh !== null"><div class="estimate-result"><span>Consumo orientativo para {{ house.occupants }} {{ house.occupants === 1 ? 'habitante' : 'habitantes' }}</span><strong>{{ number(monthlyKwh) }} kWh/mes</strong><small>Promedio nacional de España, sin ajuste local ni estacional.</small></div><p class="explanation">Cálculo aproximado: 1.546 kWh por persona al año × {{ house.occupants }} ÷ 12. Usa el indicador residencial de España de 2024; multiplicarlo por habitantes es una simplificación y puede diferir mucho del consumo real.</p><a href="https://idae.es/sites/default/files/estudios_informes_y_estadisticas/Ficha_sintesis_EE_2024_131126_accesibilidad_vf.pdf#page=5" target="_blank" rel="noopener noreferrer">Consultar fuente: IDAE, indicadores 2024</a><div class="estimate-fields"><q-input v-model="price" outlined dense inputmode="decimal" :label="`Precio de energía (${house.currency}/kWh)`" hint="Introduce la tarifa de tu contrato" /><q-input v-model="fixed" outlined dense inputmode="decimal" :label="`Otros cargos mensuales (${house.currency})`" hint="Opcional, si los conoces" /></div><p v-if="result !== null" class="estimated-cost">Coste orientativo: <strong>{{ house.currency }} {{ number(result) }}/mes</strong></p><p class="explanation">El precio lo proporcionas tú. El cálculo no incluye automáticamente impuestos, tramos horarios, potencia ni otros cargos; añádelos si corresponde. No crea gastos ni presupuestos.</p></template>
    <p v-else class="explanation">{{ house.country_code === 'ES' ? 'Indica el número de habitantes en los datos de la casa para calcular la referencia.' : 'La referencia disponible corresponde a España. Selecciona España y añade los habitantes en los datos de la casa para utilizarla.' }}</p>
  </section>
</template>

<style scoped>
.estimate-card{margin-top:20px;padding:24px 26px;background:#f5f7ff;border:1px solid #e2e7fa;border-radius:15px}.estimate-title{display:flex;gap:12px;align-items:center}.estimate-icon{width:42px;height:42px;border-radius:11px;display:grid;place-items:center;color:#5361c9;background:#e5eaff}.estimate-title h2{font-size:17px;font-weight:800}.estimate-title p,.explanation{font-size:13px;color:#596477;line-height:1.6;margin:5px 0 0}.estimate-result{display:flex;flex-direction:column;gap:4px;margin:20px 0 12px}.estimate-result span,.estimate-result small{font-size:12px;color:#596477}.estimate-result strong{font-size:25px;color:#28346f}.estimate-card a{display:inline-block;color:#4655b5;font-size:13px;margin-top:9px}.estimate-fields{display:grid;grid-template-columns:1fr 1fr;gap:14px;margin:20px 0 10px}.estimated-cost{font-size:15px;color:#28346f;margin:12px 0}.estimated-cost strong{font-size:18px}@media(max-width:600px){.estimate-card{padding:20px}.estimate-fields{grid-template-columns:1fr}}
</style>

<style scoped>
.estimate-card { background: #f8fbfe; border-color: #dce8f2; border-radius: 16px; box-shadow: 0 2px 12px #1735540a; }
.estimate-icon { background: #e5f4fc; color: #0756a3; }
.estimate-result strong, .estimated-cost { color: #073568; }
.estimate-card a { color: #0756a3; }
</style>
