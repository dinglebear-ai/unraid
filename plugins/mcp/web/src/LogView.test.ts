import { flushPromises, mount } from "@vue/test-utils";
import { describe, expect, it, vi } from "vitest";
import LogView from "./LogView.vue";

const { fetchLogs } = vi.hoisted(() => ({
  fetchLogs: vi.fn(async () => "INFO ready\nERROR example failure"),
}));
vi.mock("./lib/config-client", () => ({ fetchLogs }));

describe("MCP server log workspace", () => {
  it("exposes accessible controls, working filters and a refresh action", async () => {
    const wrapper = mount(LogView);
    await flushPromises();
    expect(wrapper.get("#mcp-log-heading").text()).toBe("Server log");
    const pane = wrapper.get('[aria-label="Server log output"]');
    expect(pane.attributes("tabindex")).toBe("0");
    expect(pane.text()).toContain("ready");
    await wrapper.get('[aria-label="Filter server log"]').setValue("failure");
    expect(pane.text()).toContain("failure");
    expect(pane.text()).not.toContain("ready");
    expect(wrapper.text()).toContain("showing 1 of 2 lines");
    await wrapper.get('[aria-label="Filter server log"]').setValue("");
    await wrapper.get('[aria-label="Minimum severity"]').setValue("ERROR");
    expect(pane.text()).toContain("failure");
    expect(pane.text()).not.toContain("ready");
    expect(wrapper.find('[aria-label="Follow server log"]').exists()).toBe(true);
    const calls = fetchLogs.mock.calls.length;
    await wrapper.get(".mcp-log-refresh").trigger("click");
    await flushPromises();
    expect(fetchLogs.mock.calls.length).toBeGreaterThan(calls);
    wrapper.unmount();
  });
});
