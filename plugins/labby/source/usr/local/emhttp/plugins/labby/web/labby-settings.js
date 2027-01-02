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
    $("lg-dirty").textContent = dirty() ? "Unsaved changes" : "";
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
      Object.entries(fields).forEach(([key, field]) => { field.value = String(config[key]); });
    }
    current = data;
    stale = false;
    const badge = $("lg-health");
    badge.dataset.health = data.health;
    badge.textContent = health[data.health];
    value($("lg-service-value"), data.service);
    value($("lg-runtime-value"), data.runtime);
    value($("lg-version-value"), data.version);
    value($("lg-configured-bind"), `${config.HTTP_HOST}:${config.HTTP_PORT}`);
    const activeHost = data.active?.HTTP_HOST ?? data.active?.host;
    const activePort = data.active?.HTTP_PORT ?? data.active?.port;
    value($("lg-active-bind"), activeHost && activePort ? `${activeHost}:${activePort}` : null);
    value($("lg-endpoint"), data.endpoint);
    notify(conflict ? "Configuration changed elsewhere. Discard changes before editing the latest settings." : data.message || "", conflict || data.health === "error");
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
    if (busy || document.hidden) return;
    busy = true;
    buttons();
    try { renderStatus(await request()); }
    catch (error) {
      stale = true;
      $("lg-health").dataset.health = "unknown";
      value($("lg-health"), "Status unavailable");
      notify(error instanceof Error ? error.message : String(error), true);
    } finally { busy = false; buttons(); }
  }

  async function mutate(payload) {
    if (busy || stale) return;
    busy = true;
    buttons();
    try { renderStatus(await request(payload), payload.action === "save"); }
    catch (error) {
      stale = true;
      $("lg-health").dataset.health = "unknown";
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
    notify(current?.message || "");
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
