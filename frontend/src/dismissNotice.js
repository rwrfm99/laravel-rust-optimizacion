import { onScopeDispose, watch } from 'vue'

export function dismissNotice(notice, delay = 3000) {
  let timer
  watch(notice, value => {
    clearTimeout(timer)
    if (value) timer = setTimeout(() => { notice.value = '' }, delay)
  })
  onScopeDispose(() => clearTimeout(timer))
}
