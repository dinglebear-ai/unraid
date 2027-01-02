import * as React from "react"
import {
  Activity,
  ArrowDown,
  ArrowUpRight,
  Blocks,
  Bot,
  ListChecks,
  LoaderCircle,
  MessageSquare,
  PanelRightClose,
  PanelRightOpen,
  SearchCode,
  ShieldCheck,
  SlidersHorizontal,
} from "lucide-react"
import { CodeBlock } from "@/components/aurora/code-block"
import { Conversation } from "@/components/aurora/ai/conversation"
import { ConnectionDiagnostics } from "@/components/aurora/connection-diagnostics"
import {
  PermissionChip,
  type ToolPermission,
} from "@/components/aurora/permissions-dropdown"
import {
  PromptInput,
  type Attachment,
} from "@/components/aurora/prompt-input"
import {
  Sheet,
  SheetBody,
  SheetContent,
  SheetDescription,
  SheetFooter,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
} from "@/components/ui/aurora/sheet"
import { Banner } from "@/components/ui/aurora/banner"
import { Button } from "@/components/ui/aurora/button"
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/aurora/select"
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/ui/aurora/tooltip"
import { useCodexAppServer } from "@/protocol"
import {
  CODEX_SHORTCUT_EVENT,
  CODEX_SHORTCUT_OPTIONS,
  codexShortcutAria,
  codexShortcutLabel,
  readCodexShortcut,
  writeCodexShortcut,
  type CodexShortcut,
} from "@/shortcut"
import {
  ContextRenderer,
  ExtensionsRenderer,
  PlanRenderer,
  RequestRenderer,
  SessionContextRenderer,
  TimelineRenderer,
} from "@/renderers"

const PERMISSIONS: ToolPermission[] = [
  {
    id: "commands",
    name: "Commands",
    description: "Command execution requires approval when Codex requests it.",
    state: "ask",
  },
  {
    id: "files",
    name: "File Changes",
    description: "File changes require approval when Codex requests it.",
    state: "ask",
  },
  {
    id: "mcp",
    name: "MCP Writes",
    description: "MCP servers can elicit confirmation before write actions.",
    state: "ask",
  },
]

const QUICK_STARTS = [
  {
    label: "Server health",
    description: "Array, pools, Docker, and VMs",
    prompt: "Inspect this Unraid server and summarize array, pool, Docker, and VM health.",
    icon: Activity,
  },
  {
    label: "Review changes",
    description: "Risks, regressions, and missing tests",
    prompt: "Review the current workspace changes and call out risks, regressions, and missing tests.",
    icon: SearchCode,
  },
  {
    label: "Plan the work",
    description: "Turn the next task into clear steps",
    prompt: "Create a concise implementation plan for the next task in this workspace.",
    icon: ListChecks,
  },
] as const

export type ChatTheme = "aurora" | "unraid"
type CodexSurface = "conversation" | "extensions" | "inspector"

export function readChatTheme(): ChatTheme {
  return localStorage.getItem("unraid-codex.theme") === "unraid" ? "unraid" : "aurora"
}

const isCodexSettingsRoute = () =>
  /\/Settings\/CodexSettings\/?$/.test(window.location.pathname)

/** Match explicit webGUI theme signals without modifying the host document. */
export function isNativeHostDark(document: Document): boolean {
  for (const element of [document.documentElement, document.body]) {
    if (!element) continue
    const explicit = element.getAttribute("data-theme")?.toLowerCase()
    if (explicit && ["black", "gray", "dark"].includes(explicit)) return true
    if (explicit && ["white", "azure", "light"].includes(explicit)) return false
    if (element.classList.contains("dark") || element.classList.contains("theme-black") || element.classList.contains("theme-gray")) return true
    if (element.classList.contains("light") || element.classList.contains("theme-white") || element.classList.contains("theme-azure")) return false
  }
  for (const stylesheet of document.querySelectorAll<HTMLLinkElement>('link[rel="stylesheet"]')) {
    if (stylesheet.disabled) continue
    const filename = new URL(stylesheet.href, document.baseURI).pathname.split("/").pop()
    if (filename && /^default-(black|gray)\.css$/i.test(filename)) return true
    if (filename && /^default-(white|azure)\.css$/i.test(filename)) return false
  }
  return false
}

export function syncNativeTheme(rootElement: HTMLElement, theme: ChatTheme) {
  const dark = theme === "unraid" && isNativeHostDark(rootElement.ownerDocument)
  rootElement.classList.toggle("dark", dark)
  rootElement.classList.toggle("light", !dark)
}

export function App({ rootElement }: { rootElement: HTMLElement }) {
  const {
    state,
    send,
    interrupt,
    answerRequest,
    rejectRequest,
    login,
    loginMcpServer,
    updateThreadSettings,
    saveMcpServer,
    removeMcpServer,
    installPlugin,
    uninstallPlugin,
    dismissNotice,
  } = useCodexAppServer()
  const [open, setOpen] = React.useState(isCodexSettingsRoute)
  const [docked, setDocked] = React.useState(
    () => localStorage.getItem("unraid-codex.docked") !== "false",
  )
  const [dockWidth, setDockWidth] = React.useState(() => {
    const stored = localStorage.getItem("unraid-codex.dock-width")
    const saved = stored == null ? Number.NaN : Number(stored)
    return Number.isFinite(saved) ? Math.min(900, Math.max(360, saved)) : 520
  })
  const [viewportWidth, setViewportWidth] = React.useState(() => window.innerWidth)
  const [theme, setTheme] = React.useState<ChatTheme>(readChatTheme)
  const [surface, setSurface] = React.useState<CodexSurface>(() =>
    isCodexSettingsRoute() ? "inspector" : "conversation",
  )
  const [permissionsOpen, setPermissionsOpen] = React.useState(false)
  const [diagnosticsOpen, setDiagnosticsOpen] = React.useState(false)
  const [shortcut, setShortcut] = React.useState<CodexShortcut>(readCodexShortcut)
  const [prompt, setPrompt] = React.useState("")
  const [attachments, setAttachments] = React.useState<Attachment[]>([])
  const [showJumpToLatest, setShowJumpToLatest] = React.useState(false)
  const scrollRef = React.useRef<HTMLDivElement>(null)
  const stickToBottomRef = React.useRef(true)

  React.useEffect(() => {
    const openSettings = () => {
      setOpen(true)
      setSurface("inspector")
    }
    window.addEventListener("unraid-codex:open-settings", openSettings)
    return () => window.removeEventListener("unraid-codex:open-settings", openSettings)
  }, [])

  React.useEffect(() => {
    const updateShortcut = () => setShortcut(readCodexShortcut())
    window.addEventListener(CODEX_SHORTCUT_EVENT, updateShortcut)
    return () => window.removeEventListener(CODEX_SHORTCUT_EVENT, updateShortcut)
  }, [])

  React.useEffect(() => {
    rootElement.dataset.chatTheme = theme
    rootElement.classList.toggle("uc-theme-unraid", theme === "unraid")
    rootElement.classList.toggle("uc-theme-aurora", theme === "aurora")
    localStorage.setItem("unraid-codex.theme", theme)
    const sync = () => syncNativeTheme(rootElement, theme)
    sync()
    if (theme !== "unraid") return
    const observer = new MutationObserver(sync)
    const host = rootElement.ownerDocument
    const themeAttributes = { attributes: true, attributeFilter: ["class", "data-theme"] }
    observer.observe(host.documentElement, themeAttributes)
    if (host.body) observer.observe(host.body, themeAttributes)
    if (host.head) observer.observe(host.head, {
      childList: true, subtree: true, attributes: true, attributeFilter: ["href", "disabled", "rel"],
    })
    return () => observer.disconnect()
  }, [rootElement, theme])

  React.useEffect(() => {
    const onResize = () => setViewportWidth(window.innerWidth)
    window.addEventListener("resize", onResize)
    return () => window.removeEventListener("resize", onResize)
  }, [])

  React.useEffect(() => {
    const node = scrollRef.current
    if (!node) return
    if (stickToBottomRef.current) {
      requestAnimationFrame(() => {
        node.scrollTo({ top: node.scrollHeight, behavior: "smooth" })
        setShowJumpToLatest(false)
      })
    } else {
      setShowJumpToLatest(true)
    }
  }, [state.items, state.requests, state.plan, state.diff, state.notices])

  React.useEffect(() => {
    // Pending requests should surface automatically only on desktop. On mobile,
    // opening the full-screen chathead must always be an explicit user action.
    if (state.requests.length && viewportWidth >= 900) setOpen(true)
  }, [state.requests.length, viewportWidth])

  React.useEffect(() => {
    const root = document.documentElement
    const active = open && docked && window.matchMedia("(min-width: 900px)").matches
    const width = Math.min(dockWidth, Math.max(360, viewportWidth - 420))
    const resizedElements = [
      document.body,
      document.querySelector<HTMLElement>("#header"),
      document.querySelector<HTMLElement>("#menu"),
      document.querySelector<HTMLElement>("#displaybox"),
      document.querySelector<HTMLElement>("#footer"),
    ].filter((element): element is HTMLElement => Boolean(element))
    const previous = resizedElements.map((element) => ({
      element,
      width: element.style.getPropertyValue("width"),
      priority: element.style.getPropertyPriority("width"),
      maxWidth: element.style.getPropertyValue("max-width"),
      maxWidthPriority: element.style.getPropertyPriority("max-width"),
    }))
    root.classList.toggle("unraid-codex-docked", active)
    root.style.setProperty("--unraid-codex-dock-width", `${width}px`)
    if (active) {
      document.body.style.setProperty("width", `calc(100vw - ${width}px)`, "important")
      document.body.style.setProperty("max-width", `calc(100vw - ${width}px)`, "important")
      for (const element of resizedElements.slice(1)) {
        const fixedFooter = element.id === "footer"
        element.style.setProperty(
          "width",
          fixedFooter ? `calc(100vw - ${width}px)` : "100%",
          "important",
        )
        element.style.setProperty(
          "max-width",
          fixedFooter ? `calc(100vw - ${width}px)` : "100%",
          "important",
        )
      }
      requestAnimationFrame(() => window.dispatchEvent(new Event("resize")))
    }
    localStorage.setItem("unraid-codex.docked", String(docked))
    localStorage.setItem("unraid-codex.dock-width", String(dockWidth))
    return () => {
      root.classList.remove("unraid-codex-docked")
      for (const entry of previous) {
        if (entry.width) {
          entry.element.style.setProperty("width", entry.width, entry.priority)
        } else {
          entry.element.style.removeProperty("width")
        }
        if (entry.maxWidth) {
          entry.element.style.setProperty("max-width", entry.maxWidth, entry.maxWidthPriority)
        } else {
          entry.element.style.removeProperty("max-width")
        }
      }
      requestAnimationFrame(() => window.dispatchEvent(new Event("resize")))
    }
  }, [dockWidth, docked, open, viewportWidth])

  React.useEffect(() => {
    if (!open || viewportWidth >= 900) return
    const previousOverflow = document.body.style.getPropertyValue("overflow")
    const previousOverscroll = document.body.style.getPropertyValue("overscroll-behavior")
    document.body.style.setProperty("overflow", "hidden", "important")
    document.body.style.setProperty("overscroll-behavior", "none", "important")
    return () => {
      if (previousOverflow) {
        document.body.style.setProperty("overflow", previousOverflow)
      } else {
        document.body.style.removeProperty("overflow")
      }
      if (previousOverscroll) {
        document.body.style.setProperty("overscroll-behavior", previousOverscroll)
      } else {
        document.body.style.removeProperty("overscroll-behavior")
      }
    }
  }, [open, viewportWidth])

  const beginResize = React.useCallback((event: React.PointerEvent<HTMLDivElement>) => {
    event.preventDefault()
    event.currentTarget.setPointerCapture(event.pointerId)
    document.body.style.userSelect = "none"
  }, [])

  const resizeDock = React.useCallback((event: React.PointerEvent<HTMLDivElement>) => {
    if (!event.currentTarget.hasPointerCapture(event.pointerId)) return
    const maximum = Math.min(900, window.innerWidth - 420)
    setDockWidth(Math.min(maximum, Math.max(360, window.innerWidth - event.clientX)))
  }, [])

  const finishResize = React.useCallback((event: React.PointerEvent<HTMLDivElement>) => {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId)
    }
    document.body.style.removeProperty("user-select")
  }, [])

  const submit = React.useCallback(
    (value: string, submittedAttachments: Attachment[]) => {
      if (!value.trim()) return
      stickToBottomRef.current = true
      setShowJumpToLatest(false)
      void send(value.trim(), submittedAttachments)
      setPrompt("")
      setAttachments([])
    },
    [send],
  )

  const selectQuickStart = React.useCallback(
    (value: string) => {
      setPrompt(value)
      requestAnimationFrame(() =>
        rootElement.querySelector<HTMLTextAreaElement>('[aria-label="Prompt input"]')?.focus(),
      )
    },
    [rootElement],
  )

  const handleConversationScroll = React.useCallback(() => {
    const node = scrollRef.current
    if (!node) return
    const distanceFromBottom = node.scrollHeight - node.scrollTop - node.clientHeight
    const nearLatest = distanceFromBottom < 96
    stickToBottomRef.current = nearLatest
    setShowJumpToLatest(!nearLatest)
  }, [])

  const jumpToLatest = React.useCallback(() => {
    const node = scrollRef.current
    if (!node) return
    stickToBottomRef.current = true
    setShowJumpToLatest(false)
    node.scrollTo({ top: node.scrollHeight, behavior: "smooth" })
  }, [])

  const currentModel =
    state.settings?.model ??
    state.config?.model ??
    state.models.find((model) => !model.hidden)?.model ??
    state.models.find((model) => !model.hidden)?.id ??
    "codex"
  const selectedModel = state.models.find(
    (model) => (model.model ?? model.id) === currentModel,
  )
  const effortOptions = (
    selectedModel?.supportedReasoningEfforts?.map(
      (option: Record<string, any>) =>
        option.reasoningEffort ?? option.effort ?? option.value,
    ) ?? ["minimal", "low", "medium", "high", "xhigh"]
  ).filter(Boolean)
  const currentEffort =
    state.settings?.effort ??
    state.config?.model_reasoning_effort ??
    effortOptions.find((option: string) => option === "medium") ??
    effortOptions[0]
  const currentPermissionProfile =
    state.settings?.activePermissionProfile?.id ??
    state.settings?.permissions ??
    state.config?.permission_profile ??
    state.permissionProfiles.find((entry) => entry.allowed !== false)?.id
  const currentApproval =
    typeof state.settings?.approvalPolicy === "string"
      ? state.settings.approvalPolicy
      : typeof state.config?.approval_policy === "string"
        ? state.config.approval_policy
        : "on-request"
  const permissionTools = PERMISSIONS.map((permission) => ({
    ...permission,
    state: currentApproval === "never" ? ("allow" as const) : ("ask" as const),
  }))

  const handleOpenChange = React.useCallback((nextOpen: boolean) => {
    setOpen(nextOpen)
    if (!nextOpen && !isCodexSettingsRoute()) {
      setSurface("conversation")
      setPermissionsOpen(false)
      setDiagnosticsOpen(false)
    }
  }, [])

  const focusConversationPrompt = React.useCallback(() => {
    requestAnimationFrame(() => {
      rootElement.querySelector<HTMLTextAreaElement>('[aria-label="Prompt input"]')?.focus()
    })
  }, [rootElement])

  return (
    <TooltipProvider delayDuration={250}>
      <Sheet open={open} onOpenChange={handleOpenChange} modal={false}>
        {!open ? (
          <Tooltip>
            <TooltipTrigger asChild>
              <SheetTrigger asChild>
                <Button
                  variant="neutral"
                  size="icon"
                  className={`uc-launcher uc-theme-${theme}`}
                  aria-label="Open Codex"
                  aria-keyshortcuts={codexShortcutAria(shortcut)}
                >
                  <Bot size={22} strokeWidth={1.65} aria-hidden />
                </Button>
              </SheetTrigger>
            </TooltipTrigger>
            <TooltipContent side="left">
              {shortcut === "disabled" ? "Open Codex" : "Open Codex · " + codexShortcutLabel(shortcut)}
            </TooltipContent>
          </Tooltip>
        ) : null}

        <SheetContent
          side="right"
          className={`uc-sheet uc-theme-${theme}`}
          data-chat-theme={theme}
          onOpenAutoFocus={(event) => {
            if (surface !== "conversation") return
            event.preventDefault()
            focusConversationPrompt()
          }}
          style={{ "--uc-dock-width": `${dockWidth}px` } as React.CSSProperties}
        >
          {docked ? (
            <div
              className="uc-resize-handle"
              role="separator"
              aria-label="Resize Codex panel"
              aria-orientation="vertical"
              aria-valuemin={360}
              aria-valuemax={900}
              aria-valuenow={dockWidth}
              tabIndex={0}
              onPointerDown={beginResize}
              onPointerMove={resizeDock}
              onPointerUp={finishResize}
              onPointerCancel={finishResize}
              onDoubleClick={() => setDockWidth(520)}
              onKeyDown={(event) => {
                if (event.key === "ArrowLeft") setDockWidth((width) => Math.min(900, width + 20))
                if (event.key === "ArrowRight") setDockWidth((width) => Math.max(360, width - 20))
                if (event.key === "Home") setDockWidth(360)
                if (event.key === "End") setDockWidth(900)
              }}
            />
          ) : null}
          <SheetHeader className="uc-header">
            <div className="uc-brand">
              <span className="uc-mark">
                <Bot size={18} strokeWidth={1.65} aria-hidden />
              </span>
              <div className="uc-brand-copy">
                <SheetTitle className="aurora-text-section">Codex</SheetTitle>
                <SheetDescription className="aurora-text-meta uc-brand-subtitle">
                  {surface === "extensions"
                    ? "Extensions workspace"
                    : surface === "inspector"
                      ? "Session inspector"
                      : "Unraid workspace"}
                </SheetDescription>
              </div>
            </div>
            <div className="uc-header-actions">
              <div className="uc-permission-menu">
                <Tooltip>
                  <TooltipTrigger asChild>
                    <span>
                      <PermissionChip
                        tools={permissionTools}
                        iconOnly
                        onClick={() => {
                          setDiagnosticsOpen(false)
                          setPermissionsOpen((current) => !current)
                        }}
                        className="uc-header-shield"
                      />
                    </span>
                  </TooltipTrigger>
                  <TooltipContent side="bottom">Session permissions</TooltipContent>
                </Tooltip>
                {permissionsOpen ? (
                  <div
                    className="uc-header-popover"
                    role="dialog"
                    aria-label="Session permissions"
                  >
                    <div className="uc-permission-popover-heading">
                      <span className="uc-permission-popover-icon">
                        <ShieldCheck size={17} strokeWidth={1.7} aria-hidden />
                      </span>
                      <div>
                        <div className="aurora-text-label">Session permissions</div>
                        <div className="aurora-text-meta">
                          Policy changes apply to subsequent turns in this session.
                        </div>
                      </div>
                    </div>
                    <div className="uc-permission-section">
                      <div className="aurora-text-label">Permission Profile</div>
                    <Select
                      value={String(currentPermissionProfile ?? "")}
                      onValueChange={(permissions) => {
                        void updateThreadSettings({ permissions })
                        setPermissionsOpen(false)
                      }}
                    >
                      <SelectTrigger
                        tone="orange"
                        className="uc-permission-select"
                        aria-label="Quick permission profile"
                      >
                        <SelectValue placeholder="Default profile" />
                      </SelectTrigger>
                      <SelectContent tone="orange">
                        {state.permissionProfiles
                          .filter((entry) => entry.allowed !== false)
                          .map((entry) => (
                            <SelectItem key={entry.id} value={entry.id}>
                              {entry.name ?? entry.id}
                            </SelectItem>
                          ))}
                      </SelectContent>
                    </Select>
                    </div>
                    <div className="uc-permission-section">
                      <div className="aurora-text-label">Approval Gate</div>
                      <div className="uc-approval-toggle">
                        {[
                          ["untrusted", "Strict"],
                          ["on-request", "Ask"],
                          ["never", "Allow"],
                        ].map(([value, label]) => (
                          <Button
                            key={value}
                            variant="plain"
                            size="unstyled"
                            className={`uc-policy-option${currentApproval === value ? " is-active" : ""}`}
                            aria-pressed={currentApproval === value}
                            onClick={() => {
                              void updateThreadSettings({ approvalPolicy: value })
                              setPermissionsOpen(false)
                            }}
                          >
                            {label}
                          </Button>
                        ))}
                      </div>
                    </div>
                  </div>
                ) : null}
              </div>
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button
                    variant="ghost"
                    size="sm"
                    className={`uc-dock-toggle uc-surface-toggle${surface === "extensions" ? " is-active" : ""}`}
                    aria-pressed={surface === "extensions"}
                    aria-label={surface === "extensions" ? "Back to conversation" : "Open extensions"}
                    onClick={() => {
                      setPermissionsOpen(false)
                      setSurface((current) =>
                        current === "extensions" ? "conversation" : "extensions",
                      )
                    }}
                  >
                    <Blocks size={16} aria-hidden />
                    <span className="uc-surface-toggle-label">Extensions</span>
                  </Button>
                </TooltipTrigger>
                <TooltipContent side="bottom">
                  {surface === "extensions" ? "Back to conversation" : "Extensions"}
                </TooltipContent>
              </Tooltip>
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button
                    variant="ghost"
                    size="sm"
                    className={`uc-dock-toggle uc-surface-toggle${surface === "inspector" ? " is-active" : ""}`}
                    aria-pressed={surface === "inspector"}
                    aria-label={surface === "inspector" ? "Back to conversation" : "Inspect session"}
                    onClick={() => {
                      setPermissionsOpen(false)
                      setSurface((current) =>
                        current === "inspector" ? "conversation" : "inspector",
                      )
                    }}
                  >
                    <SlidersHorizontal size={16} aria-hidden />
                    <span className="uc-surface-toggle-label">Session</span>
                  </Button>
                </TooltipTrigger>
                <TooltipContent side="bottom">
                  {surface === "inspector" ? "Back to conversation" : "Session Inspector"}
                </TooltipContent>
              </Tooltip>
              <Tooltip>
                <TooltipTrigger asChild>
                  <Button
                    variant="ghost"
                    size="icon"
                    className="uc-dock-toggle"
                    aria-label={docked ? "Undock Codex" : "Dock Codex to the right"}
                    onClick={() => setDocked((current) => !current)}
                  >
                    {docked ? (
                      <PanelRightClose size={17} aria-hidden />
                    ) : (
                      <PanelRightOpen size={17} aria-hidden />
                    )}
                  </Button>
                </TooltipTrigger>
                <TooltipContent side="bottom">
                  {docked ? "Use as overlay" : "Dock to the right"}
                </TooltipContent>
              </Tooltip>
              <ConnectionDiagnostics
                state={state}
                open={diagnosticsOpen}
                onOpenChange={(nextOpen) => {
                  setPermissionsOpen(false)
                  setDiagnosticsOpen(nextOpen)
                }}
              />
            </div>
          </SheetHeader>

          <SheetBody className="uc-conversation-shell">
            {surface === "inspector" ? (
              <div className="uc-inspector">
                <div className="uc-inspector-heading">
                  <div className="uc-inspector-heading-copy">
                    <div className="aurora-text-section uc-inspector-title"><SlidersHorizontal size={16} strokeWidth={1.7} aria-hidden /> Session Inspector</div>
                    <div className="aurora-text-meta">
                      Model, policy, runtime, usage, and diagnostics for the active thread.
                    </div>
                  </div>
                  <Select
                    value={theme}
                    onValueChange={(value) => setTheme(value as ChatTheme)}
                  >
                    <SelectTrigger tone="neutral" className="uc-inspector-theme" aria-label="Chat theme">
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent tone="neutral">
                      <SelectItem value="aurora">Aurora Light</SelectItem>
                      <SelectItem value="unraid">Unraid (follow host)</SelectItem>
                    </SelectContent>
                  </Select>
                </div>
                <div className="uc-theme-setting uc-shortcut-setting">
                  <div className="uc-shortcut-setting-copy">
                    <div className="aurora-text-label">Global launcher shortcut</div>
                    <div className="aurora-text-meta">
                      Opens Codex and focuses the prompt. Editable fields always keep their keystrokes.
                    </div>
                  </div>
                  <Select
                    value={shortcut}
                    onValueChange={(value) => {
                      const next = value as CodexShortcut
                      writeCodexShortcut(next)
                      setShortcut(next)
                    }}
                  >
                    <SelectTrigger
                      tone="neutral"
                      className="uc-shortcut-select"
                      aria-label="Codex launcher shortcut"
                    >
                      <SelectValue />
                    </SelectTrigger>
                    <SelectContent tone="neutral">
                      {CODEX_SHORTCUT_OPTIONS.map((option) => (
                        <SelectItem key={option.value} value={option.value}>
                          {option.label}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
                <SessionContextRenderer
                  state={state}
                  onUpdateSettings={(settings) => void updateThreadSettings(settings)}
                />
              </div>
            ) : surface === "extensions" ? (
              <ExtensionsRenderer
                state={state}
                onMcpLogin={(name) => void loginMcpServer(name)}
                onSaveMcpServer={(definition) => saveMcpServer(definition)}
                onRemoveMcpServer={(name) => removeMcpServer(name)}
                onInstallPlugin={(plugin) => installPlugin(plugin)}
                onUninstallPlugin={(plugin) => uninstallPlugin(plugin)}
              />
            ) : (
              <>
              <Conversation
                ref={scrollRef}
                className="uc-conversation"
                maxHeight={Number.MAX_SAFE_INTEGER}
                onScroll={handleConversationScroll}
                style={{
                  height: "100%",
                  maxHeight: "none",
                  border: 0,
                  borderRadius: 0,
                  boxShadow: "none",
                }}
              >
            {state.initialized &&
            state.requiresOpenaiAuth === true &&
            !state.authenticated ? (
              <Banner
                variant="info"
                title="Sign in to Codex"
                description="Use your ChatGPT account in this isolated container."
                action={
                  <Button variant="aurora" size="sm" onClick={() => void login()}>
                    Sign In
                  </Button>
                }
              />
            ) : null}

            {state.deviceLogin ? (
              <div className="uc-device-login">
                <div className="aurora-text-label">Device Code</div>
                <div className="uc-device-code">{state.deviceLogin.userCode}</div>
                <Button
                  variant="aurora"
                  size="sm"
                  onClick={() =>
                    window.open(state.deviceLogin?.verificationUrl, "_blank", "noopener")
                  }
                >
                  Open Sign-In Page
                </Button>
              </div>
            ) : null}

            {state.notices.map((notice) => (
              <Banner
                key={notice.id}
                variant={notice.tone}
                title={notice.title}
                description={notice.description}
                onDismiss={() => dismissNotice(notice.id)}
              />
            ))}

            {!state.initialized ? (
              <div className="uc-boot-state" role="status" aria-live="polite">
                <span className="uc-boot-state-icon" aria-hidden>
                  <LoaderCircle size={20} strokeWidth={1.7} />
                </span>
                <div>
                  <div className="aurora-text-label">Starting Codex</div>
                  <div className="aurora-text-meta">
                    Connecting to the isolated app server and restoring your session.
                  </div>
                </div>
              </div>
            ) : null}

            {state.initialized &&
            !state.items.length &&
            !state.requests.length &&
            !state.plan &&
            !state.diff ? (
              <div className="uc-empty">
                <div className="uc-empty-hero">
                  <span className="uc-empty-mark">
                    <MessageSquare size={22} strokeWidth={1.65} aria-hidden />
                  </span>
                  <div className="aurora-text-display-2">What can I help with?</div>
                  <div className="aurora-text-body uc-muted">
                    Ask about this server, review the workspace, or plan what comes next.
                  </div>
                </div>
                <div className="uc-quick-starts" aria-label="Quick starts">
                  {QUICK_STARTS.map(({ label, description, prompt: quickPrompt, icon: Icon }) => (
                    <Button
                      key={label}
                      type="button"
                      variant="plain"
                      size="unstyled"
                      className="uc-quick-start"
                      onClick={() => selectQuickStart(quickPrompt)}
                    >
                      <span className="uc-quick-start-icon">
                        <Icon size={17} strokeWidth={1.7} aria-hidden />
                      </span>
                      <span className="uc-quick-start-copy">
                        <span className="uc-quick-start-label">{label}</span>
                        <span className="uc-quick-start-description">{description}</span>
                      </span>
                      <span className="uc-quick-start-arrow" aria-hidden>
                        <ArrowUpRight size={16} strokeWidth={1.7} />
                      </span>
                    </Button>
                  ))}
                </div>
              </div>
            ) : null}

            <TimelineRenderer entries={state.items} theme={theme} skills={state.skills} />

            {state.plan ? (
              <PlanRenderer plan={state.plan} streaming={Boolean(state.activeTurnId)} />
            ) : null}

            {state.diff ? (
              <CodeBlock
                code={state.diff}
                language="diff"
                filename="Current Turn Diff"
                showLineNumbers
                variant="diff"
              />
            ) : null}

            {state.requests.map((request) => (
              <RequestRenderer
                key={String(request.id)}
                request={request}
                answer={(result) => answerRequest(request, result)}
                reject={(message) => rejectRequest(request, message)}
              />
            ))}
              </Conversation>
              {showJumpToLatest ? (
                <Button
                  type="button"
                  variant="neutral"
                  size="sm"
                  className="uc-jump-latest"
                  onClick={jumpToLatest}
                  aria-label="Jump to latest message"
                >
                  <ArrowDown size={14} strokeWidth={1.8} aria-hidden />
                  Latest
                </Button>
              ) : null}
              </>
            )}
          </SheetBody>

          {surface === "conversation" ? <SheetFooter className="uc-footer">
            {state.tokenUsage ? <ContextRenderer tokenUsage={state.tokenUsage} /> : null}
            <div className="uc-prompt">
              <PromptInput
              value={prompt}
              onChange={setPrompt}
              onSubmit={submit}
              onStop={() => void interrupt()}
              attachments={attachments}
              onAddAttachment={(attachment) =>
                setAttachments((current) => [...current, attachment])
              }
              onRemoveAttachment={(id) =>
                setAttachments((current) =>
                  current.filter((attachment) => attachment.id !== id),
                )
              }
              model={String(currentModel)}
              onModelChange={(model) => void updateThreadSettings({ model })}
              models={
                state.models.length
                  ? state.models
                      .filter((model) => !model.hidden)
                      .map((model) => ({
                        id: model.model ?? model.id,
                        label: model.displayName ?? model.model ?? model.id,
                      }))
                  : [{ id: "codex", label: "Codex" }]
              }
              isStreaming={Boolean(state.activeTurnId)}
              placeholder={theme === "unraid" ? "Ask Codex about your server…" : "Ask about your server or workspace…"}
              toolbarStart={
                <Select
                  value={String(currentEffort)}
                  onValueChange={(effort) => void updateThreadSettings({ effort })}
                >
                  <SelectTrigger
                    tone="neutral"
                    className="uc-effort-select"
                    aria-label="Quick reasoning effort"
                  >
                    <SelectValue placeholder="Effort" />
                  </SelectTrigger>
                  <SelectContent tone="neutral">
                    {effortOptions.map((effort: string) => (
                      <SelectItem key={effort} value={effort}>
                        {effort.charAt(0).toUpperCase() + effort.slice(1)}
                      </SelectItem>
                    ))}
                  </SelectContent>
                </Select>
              }
              slashCommands={[
                { id: "review", label: "/review", description: "Review workspace changes" },
                { id: "plan", label: "/plan", description: "Create an implementation plan" },
                { id: "status", label: "/status", description: "Inspect the current environment" },
              ]}
              mentionItems={[
                { id: "workspace", label: "/workspace", kind: "folder" },
                { id: "instructions", label: "AGENTS.md", kind: "file" },
              ]}
              showSlashButton={false}
              showMentionButton={false}
              />
            </div>
          </SheetFooter> : null}
        </SheetContent>
      </Sheet>
    </TooltipProvider>
  )
}
