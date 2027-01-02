<script setup lang="ts">
/** Lets MCP servers on other machines use this box's host helper over SSH. */
import { computed, onMounted, ref, watch } from "vue";
import { Button, HelpText, Input, Label } from "./components/ui";
import { inspectKey, pairServer, unpairServer, type PairingState } from "./lib/config-client";

const props = defineProps<{ pairing: PairingState; helperOn: boolean }>();
const emit = defineEmits<{ changed: [PairingState] }>();

const key = ref("");
const name = ref("");
const fingerprint = ref("");
const busy = ref(false);
const error = ref("");

const settingsLine = computed(() =>
  props.pairing.hostKey
    ? `${window.location.hostname}:${props.pairing.sshPort} ${props.pairing.hostKey}`
    : "",
);

watch(key, async (value) => {
  fingerprint.value = "";
  error.value = "";
  if (!value.trim()) return;
  try {
    const found = await inspectKey(value);
    if (key.value === value) fingerprint.value = found;
  } catch (e) {
    if (key.value === value) error.value = e instanceof Error ? e.message : String(e);
  }
});

async function change(action: () => Promise<PairingState>): Promise<boolean> {
  busy.value = true;
  error.value = "";
  try {
    emit("changed", await action());
    return true;
  } catch (e) {
    error.value = e instanceof Error ? e.message : String(e);
    return false;
  } finally {
    busy.value = false;
  }
}

async function allow() {
  if (await change(() => pairServer(key.value, name.value))) {
    key.value = "";
    name.value = "";
  }
}

async function remove(server: PairingState["servers"][number]) {
  if (!window.confirm(`Stop ${server.name} from using the host helper on this box? It can't connect again. To cut a connection that is open right now, switch the host helper off.`)) return;
  await change(() => unpairServer(server.key));
}

onMounted(() => {
  // `runraid host add` links here with its key. It is only filled in: letting
  // the server in still takes a name and a click.
  key.value = new URLSearchParams(window.location.search).get("pair") ?? "";
});
</script>

<template>
  <section class="rounded-lg border border-border bg-card p-3 flex flex-col gap-2 min-w-0">
    <h3 class="text-[11px] font-semibold tracking-[0.08em] uppercase text-muted-foreground">Other servers</h3>
    <HelpText>
      Lets an Unraid MCP server on another machine use the host helper on this box. It gets an SSH key
      that can reach the helper and nothing else, and only the parts switched on under Host helper.
    </HelpText>

    <p v-if="error" role="alert" class="text-xs text-destructive">{{ error }}</p>
    <p v-if="!pairing.sshOn" class="text-xs text-destructive">
      SSH is off on this box, so no other server can reach it. Turn it on in Settings &gt; Management Access.
    </p>
    <p v-if="!helperOn" class="text-xs text-destructive">
      The host helper isn't running, so other servers get no answer. Switch it on under Host helper.
    </p>

    <div v-for="server in pairing.servers" :key="server.key" class="flex items-center gap-2 min-w-0">
      <span class="text-sm">{{ server.name }}</span>
      <span class="font-mono text-xs text-muted-foreground truncate flex-1">{{ server.fingerprint }}</span>
      <Button size="sm" variant="ghost" class="px-2" :disabled="busy" @click="remove(server)">Remove</Button>
    </div>
    <template v-if="pairing.servers.length && settingsLine">
      <p class="text-xs text-muted-foreground">
        Put this line in the other server's settings, as <span class="font-mono">runraid host add</span> says.
        Change the address if that server reaches this box under another one.
      </p>
      <code class="font-mono text-xs break-all select-all rounded-md border border-border bg-background px-2 py-1.5">{{ settingsLine }}</code>
    </template>

    <div class="grid grid-cols-[9.5rem_minmax(0,1fr)] items-center gap-x-3 gap-y-2">
      <Label for="pair-key" class="text-sm leading-tight">Key to let in</Label>
      <Input id="pair-key" v-model="key" class="h-8 font-mono text-sm" placeholder="ssh-ed25519 …" />
      <template v-if="fingerprint">
        <span class="text-sm">Fingerprint</span>
        <span class="font-mono text-xs break-all">{{ fingerprint }}</span>
        <Label for="pair-name" class="text-sm leading-tight">Name for it</Label>
        <Input id="pair-name" v-model="name" class="h-8 text-sm" placeholder="tootie" />
      </template>
    </div>
    <template v-if="fingerprint">
      <p class="text-xs text-muted-foreground">
        Allow it only if <span class="font-mono">runraid host add</span> showed you this same fingerprint. If you
        came here from a link someone sent you, close the page.
      </p>
      <div>
        <Button size="sm" :disabled="busy || !name.trim()" @click="allow">Allow this server</Button>
      </div>
    </template>
  </section>
</template>
