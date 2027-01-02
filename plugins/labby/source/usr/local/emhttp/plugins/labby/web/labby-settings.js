(() => {
  "use strict";
  const root = document.getElementById("labby-gateway");
  if (!root) return;
  const $ = (id) => root.querySelector(`#${id}`);
  const endpoint = "/plugins/labby/include/config.php";
  const fields = { SERVICE: $("lg-service"), RUNTIME: $("lg-runtime"), HTTP_HOST: $("lg-host"), HTTP_PORT: $("lg-port") };
  const health = { stopped: "Stopped", starting: "Starting", ready: "Ready", degraded: "Degraded", error: "Error" };
  let loaded = null;
  let current = null;
  let busy = false;
  let polling = false;
  let revision = 0;
  let stale = true;
  let conflict = false;
  let timer;

  const value = (element, text) => { element.textContent = text == null || text === "" ? "—" : String(text); };
  const inputs = () => Object.fromEntries(Object.entries(fields).map(([key, field]) => [key, field.value]));
  const dirty = () => loaded && Object.keys(fields).some((key) => String(loaded[key]) !== fields[key].value);
  const notify = (message, isError = false) => {
    const notice = $("lg-notice");
    notice.hidden = !message;
    notice.dataset.error = String(isError);
    notice.textContent = message || "";
  };
  function buttons() {
    const valid = $("lg-form").checkValidity();
    $("lg-fields").disabled = busy || stale || !loaded;
    $("lg-refresh").disabled = busy;
    $("lg-save").disabled = busy || stale || conflict || !dirty() || !valid;
    $("lg-reset").disabled = busy || !dirty();
    $("lg-dirty").textContent = dirty() ? "Unsaved changes" : "Saving doesn’t restart Labby.";
    const ready = !busy && !stale && current && !dirty();
    $("lg-start").disabled = !ready || current.service !== "enabled" || !["stopped", "error"].includes(current.health);
    $("lg-stop").disabled = !ready || !["ready", "starting", "degraded"].includes(current.health);
    $("lg-restart").disabled = !ready || current.service !== "enabled" || !["ready", "degraded"].includes(current.health);
  }

  function renderStatus(data, replace = false) {
    const config = data?.configured;
    if (!data || !config || !["enabled", "disabled"].includes(config.SERVICE) ||
        !["managed", "external"].includes(config.RUNTIME) || config.HTTP_HOST !== "127.0.0.1" ||
        !/^\d+$/.test(String(config.HTTP_PORT)) || Number(config.HTTP_PORT) < 1 || Number(config.HTTP_PORT) > 65535 || !Object.hasOwn(health, data.health)) {
      throw new Error("Gateway returned an invalid status response.");
    }
    const changed = dirty();
    conflict = !replace && changed && Object.keys(fields).some((key) => String(loaded[key]) !== String(config[key]));
    if (replace || !loaded || !changed) {
      loaded = { ...config };
      Object.entries(fields).forEach(([key, field]) => { if (field.value !== String(config[key])) field.value = String(config[key]); });
    }
    current = data;
    stale = false;
    const badge = $("lg-health");
    badge.dataset.health = data.health;
    badge.textContent = health[data.health];
    $("lg-start").hidden = !["stopped", "error"].includes(data.health);
    $("lg-stop").hidden = $("lg-restart").hidden = !$("lg-start").hidden;
    $("lg-version-value").textContent = data.version ? "v" + String(data.version).replace(/^v/, "") : "";
    root.dataset.health = data.health;
    value($("lg-configured-bind"), `${config.HTTP_HOST}:${config.HTTP_PORT}`);
    const activeHost = data.active?.HTTP_HOST ?? data.active?.host;
    const activePort = data.active?.HTTP_PORT ?? data.active?.port;
    value($("lg-active-bind"), activeHost && activePort ? `${activeHost}:${activePort}` : null);
    value($("lg-endpoint"), data.endpoint);
    const mismatch = activePort && String(activePort) !== String(config.HTTP_PORT);
    const verified = data.health === "ready" && !!data.endpoint;
    $("lg-endpoint-label").hidden = $("lg-endpoint").hidden = !verified;
    $("lg-saved-label").hidden = $("lg-configured-bind").hidden = verified && !mismatch;
    $("lg-live-label").hidden = $("lg-active-bind").hidden = verified || !mismatch;
    const port = activePort || config.HTTP_PORT;
    value($("lg-tunnel"), "ssh -N -L " + port + ":127.0.0.1:" + port + " user@server");
    let message = data.message || "";
    if (data.health === "ready") message = mismatch ? "Restart Labby to use the saved port." : "";
    if (data.health === "stopped") message = config.SERVICE === "enabled" ? "Select Start to run Labby now." : "Enable startup, save your changes, then select Start.";
    notify(conflict ? "Configuration changed elsewhere. Discard changes before editing the latest settings." : message, conflict || data.health === "error");
    buttons();
  }

  async function request(payload) {
    const options = { credentials: "same-origin", cache: "no-store" };
    if (payload) {
      if (!window.csrf_token) throw new Error("Reload the settings page to refresh the session.");
      options.method = "POST";
      options.body = new URLSearchParams({ csrf_token: window.csrf_token, payload: JSON.stringify(payload) });
    }
    const response = await fetch(endpoint, options);
    const data = await response.json();
    if (!response.ok || data.error) throw new Error(data.error || `Request failed (${response.status})`);
    return data;
  }

  async function refresh() {
    if (busy || polling || document.hidden) return;
    const snapshot = revision;
    polling = true;
    try {
      const response = await request();
      if (snapshot === revision) renderStatus(response);
    }
    catch (error) {
      if (snapshot !== revision) return;
      stale = true;
      root.dataset.health = $("lg-health").dataset.health = "unknown";
      value($("lg-health"), "Status unavailable");
      notify(error instanceof Error ? error.message : String(error), true);
    } finally { polling = false; buttons(); }
  }

  async function mutate(payload) {
    if (busy || stale) return;
    revision++;
    busy = true;
    buttons();
    try { renderStatus(await request(payload), payload.action === "save"); }
    catch (error) {
      stale = true;
      root.dataset.health = $("lg-health").dataset.health = "unknown";
      value($("lg-health"), "Status unavailable");
      notify(error instanceof Error ? error.message : String(error), true);
    } finally { busy = false; buttons(); }
  }

  $("lg-form").addEventListener("input", buttons);
  $("lg-form").addEventListener("change", buttons);
  $("lg-form").addEventListener("submit", (event) => {
    event.preventDefault();
    if (!dirty() || !$("lg-form").checkValidity() || busy || stale || conflict) return;
    const selected = inputs();
    if (selected.RUNTIME === "external" && loaded.RUNTIME !== "external" &&
        !window.confirm("Use the existing Incus runtime without taking ownership of it?")) return;
    void mutate({ action: "save", changes: selected });
  });
  $("lg-reset").addEventListener("click", () => {
    if (!loaded) return;
    if (current?.configured) loaded = { ...current.configured };
    conflict = false;
    if (current && !stale) renderStatus(current, true);
    Object.entries(fields).forEach(([key, field]) => { field.value = String(loaded[key]); });
    buttons();
  });
  $("lg-refresh").addEventListener("click", refresh);
  for (const op of ["start", "stop", "restart"]) {
    $("lg-" + op).addEventListener("click", () => void mutate({ action: "service", op }));
  }
  const startTimer = () => {
    clearInterval(timer);
    if (!document.hidden) { void refresh(); timer = setInterval(refresh, 5000); }
  };
  document.addEventListener("visibilitychange", startTimer);
  window.addEventListener("pagehide", () => clearInterval(timer), { once: true });
  startTimer();
})();
