<script setup lang="ts">
/** Which user scripts the host helper may run. */
import { ref } from "vue";
import { Button, HelpText } from "./components/ui";
import { allowScript, type UserScript } from "./lib/config-client";

defineProps<{ scripts: UserScript[] }>();
const emit = defineEmits<{ changed: [UserScript[]] }>();

const busy = ref(false);
const error = ref("");

async function set(script: UserScript, allow: boolean) {
  busy.value = true;
  error.value = "";
  try {
    emit("changed", await allowScript(script.name, allow));
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <section class="rounded-lg border border-border bg-card p-3 flex flex-col gap-2 min-w-0">
    <h3 class="text-[11px] font-semibold tracking-[0.08em] uppercase text-muted-foreground">User scripts</h3>
    <HelpText>
      Scripts an MCP client may run, once Run user scripts is on under Host helper. You allow a script as
      it is now: after any edit it needs your OK again. Allow only scripts that are safe to run at any time.
    </HelpText>
    <p v-if="error" role="alert" class="text-xs text-destructive">{{ error }}</p>
    <div v-for="script in scripts" :key="script.name" class="flex items-center gap-2 min-w-0">
      <span class="text-sm truncate flex-1">{{ script.name }}</span>
      <span v-if="script.state === 'allowed'" class="text-xs text-muted-foreground">Allowed</span>
      <span v-if="script.state === 'changed'" class="text-xs text-destructive">Changed since you allowed it</span>
      <Button v-if="script.state !== 'allowed'" size="sm" :disabled="busy" :aria-label="`Allow ${script.name}`" @click="set(script, true)">Allow</Button>
      <Button v-if="script.state !== 'off'" size="sm" variant="ghost" class="px-2" :disabled="busy" :aria-label="`Stop allowing ${script.name}`" @click="set(script, false)">Stop allowing</Button>
    </div>
  </section>
</template>
