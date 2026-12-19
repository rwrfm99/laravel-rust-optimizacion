<script setup>
defineProps({ title: String, value: String, description: String, icon: String, status: String })
</script>

<template>
  <article class="metric-card" :class="status">
    <div class="metric-icon"><q-icon :name="icon" size="20px" /></div>
    <span>{{ title }}</span><strong>{{ value }}</strong><small>{{ description }}</small>
  </article>
</template>

<style scoped>
.metric-card{min-width:0;display:flex;flex-direction:column;gap:5px;padding:13px 16px;background:#fff;border:1px solid #e4ebf1;border-radius:14px;box-shadow:0 2px 12px #1735540a}
.metric-icon{display:grid;place-items:center;width:30px;height:30px;border-radius:50%;background:#eef6fc;color:#0756a3;margin-bottom:1px}
.income .metric-icon{color:#187c56;background:#edf8f2}.expense .metric-icon{color:#b44848;background:#fff2f1}
span{font-size:12px;color:#65758a}strong{font-size:clamp(18px,1.5vw,22px);line-height:1.2;color:#172d45;overflow-wrap:anywhere}small{font-size:11px;color:#718092}
</style>
