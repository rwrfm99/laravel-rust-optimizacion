<script setup>
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'

const props = defineProps({ disabled: Boolean, userId: { type: [String, Number], required: true } })
const emit = defineEmits(['add'])
const size = 56, margin = 12
const position = ref({ x: 1, y: 0.82 })
const viewport = ref({ width: window.innerWidth, height: window.innerHeight })
let drag = null, moved = false
const key = computed(() => `floating-movement-position:${props.userId}`)
const limits = () => ({ x: Math.max(0, viewport.value.width - size - margin * 2), y: Math.max(0, viewport.value.height - size - margin * 2) })
const clamp = value => Math.max(0, Math.min(1, value))
const style = computed(() => { const max = limits(); return { left: `${margin + position.value.x * max.x}px`, top: `${margin + position.value.y * max.y}px` } })
function save() { try { localStorage.setItem(key.value, JSON.stringify(position.value)) } catch {} }
function load() {
  position.value = { x: 1, y: 0.82 }
  try { const value = JSON.parse(localStorage.getItem(key.value)); if (Number.isFinite(value?.x) && Number.isFinite(value?.y)) position.value = { x: clamp(value.x), y: clamp(value.y) } } catch {}
}
function down(event) {
  if (props.disabled || event.button !== 0) return
  moved = false
  drag = { id: event.pointerId, startX: event.clientX, startY: event.clientY, x: position.value.x, y: position.value.y }
  event.currentTarget.setPointerCapture(event.pointerId)
}
function move(event) {
  if (!drag || event.pointerId !== drag.id) return
  const dx = event.clientX - drag.startX, dy = event.clientY - drag.startY
  if (Math.hypot(dx, dy) > 5) moved = true
  if (!moved) return
  const max = limits()
  position.value = { x: clamp(drag.x + dx / (max.x || 1)), y: clamp(drag.y + dy / (max.y || 1)) }
}
function up(event) { if (!drag || event.pointerId !== drag.id) return; if (moved) save(); drag = null }
function cancel() { if (drag) { position.value = { x: drag.x, y: drag.y }; drag = null; moved = false } }
function activate() { if (moved) { moved = false; return }; emit('add') }
function moveKey(event) {
  const directions = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }
  const direction = directions[event.key]
  if (!direction) return
  event.preventDefault()
  const max = limits(), step = event.shiftKey ? 50 : 10
  position.value = { x: clamp(position.value.x + direction[0] * step / (max.x || 1)), y: clamp(position.value.y + direction[1] * step / (max.y || 1)) }
  save()
}
function resize() { viewport.value = { width: window.innerWidth, height: window.innerHeight } }
watch(key, load)
onMounted(() => { load(); window.addEventListener('resize', resize) })
onUnmounted(() => window.removeEventListener('resize', resize))
</script>

<template>
  <button type="button" class="floating-movement" :style="style" :disabled="disabled"
    aria-label="Añadir movimiento. Usa las flechas para mover este botón."
    title="Añadir movimiento · arrastra para mover" @pointerdown="down" @pointermove="move"
    @pointerup="up" @pointercancel="cancel" @keydown="moveKey" @click="activate">
    <q-icon name="add" size="28px" class="movement-icon" />
  </button>
</template>

<style scoped>
.floating-movement{position:fixed;z-index:1000;width:56px;height:56px;border:0;border-radius:50%;display:grid;place-items:center;background:#5965de;color:white;box-shadow:0 8px 24px #27378355;cursor:grab;touch-action:none}
.floating-movement:active{cursor:grabbing}.floating-movement:focus-visible{outline:3px solid #253ca3;outline-offset:3px}.floating-movement:disabled{opacity:.5;cursor:not-allowed}

@media (prefers-reduced-motion: no-preference) {
  .floating-movement:not(:disabled) .movement-icon {
    animation: movement-tilt 2.25s ease-in-out 2;
  }

  .floating-movement:is(:active, :focus-visible) .movement-icon {
    animation-play-state: paused;
  }
}

@keyframes movement-tilt {
  0%, 15%, 42%, 100% { transform: rotate(0deg); }
  26% { transform: rotate(-10deg); }
  34% { transform: rotate(6deg); }
}
</style>
