import { isTauri } from "@tauri-apps/api/core";
import type { CommitPromptLocale, Locale } from "../i18n/runtime";

export type ModelType = "openai" | "anthropic";

export interface Model {
  model_hash: string;
  sort_order: number;
  display_name: string;
  group_name: string | null;
  type: ModelType;
  base_url: string;
  use_full_url: boolean;
  api_key: string;
  tooltip_data: string;
  model_id: string;
  reasoning_effort: string | null;
  openai_endpoint: string;
  openai_extra_params_enabled: boolean;
  openai_extra_params: Record<string, unknown>;
  custom_headers_enabled: boolean;
  custom_headers: Record<string, string>;
  anthropic_extra_params_enabled: boolean;
  anthropic_extra_params: Record<string, unknown>;
  context_window_tokens: number | null;
  max_completion_tokens: number | null;
  anthropic_max_tokens: number | null;
  anthropic_thinking_effort: string | null;
  thinking_budget_tokens: number | null;
  created_at_ms: number;
  updated_at_ms: number;
}

export interface ModelInput {
  sort_order: number;
  display_name: string;
  group_name: string | null;
  type: ModelType;
  base_url: string;
  use_full_url: boolean;
  api_key: string;
  tooltip_data: string;
  model_id: string;
  reasoning_effort: string | null;
  openai_endpoint: string;
  openai_extra_params_enabled: boolean;
  openai_extra_params: Record<string, unknown>;
  custom_headers_enabled: boolean;
  custom_headers: Record<string, string>;
  anthropic_extra_params_enabled: boolean;
  anthropic_extra_params: Record<string, unknown>;
  context_window_tokens: number | null;
  max_completion_tokens: number | null;
  anthropic_max_tokens: number | null;
  anthropic_thinking_effort: string | null;
  thinking_budget_tokens: number | null;
}

export interface ModelDiscoveryInput {
  type: ModelType;
  base_url: string;
  api_key: string;
  custom_headers_enabled: boolean;
  custom_headers: Record<string, string>;
}

export interface ProviderSummaryQuery {
  vendorId: string;
  modelHash: string;
}

export interface ProviderBalanceAmount {
  currency: string;
  amount: number;
}

export interface ProviderBalanceHistoryPoint {
  currency: string;
  amount: number;
  recordedAtMs: number;
}

export type ProviderBalanceStatus = "ok" | "unsupported" | "missing_key" | "error";

export interface ProviderBalance {
  vendorId: string;
  status: ProviderBalanceStatus;
  balances: ProviderBalanceAmount[];
  history: ProviderBalanceHistoryPoint[];
  error: string | null;
  updatedAtMs: number;
}

export interface LegacyModelImportPreviewItem {
  model_hash: string;
  display_name: string;
  model_id: string;
  type: ModelType;
  existing: boolean;
}

export interface LegacyModelImportPreview {
  source: string;
  total: number;
  new_models: number;
  existing_models: number;
  models: LegacyModelImportPreviewItem[];
}

export interface LegacyModelImportResult {
  imported: number;
  skipped: number;
  total: number;
}

export interface ModelConnectivityResult {
  duration_ms: number;
  first_valid_response_ms: number | null;
  output_tokens: number;
  tokens_per_second: number;
  tokens_estimated: boolean;
  output: string;
}

export type CaState = "missing" | "untrusted" | "ready" | "invalid";
export type IntegrationState = "disabled" | "enabled" | "degraded";
export interface CursorHarnessStatus {
  platform: string;
  ca: CaState;
  configured_models: number;
  enabled_models: number;
  integration: IntegrationState;
  settings_applied: boolean;
  proxy_url: string | null;
  ca_install_command: string | null;
}

export interface ClientAppInfo {
  installed: boolean | null;
  version: string | null;
}

export interface ClaudeHarnessStatus {
  config_path: string;
  configured_models: number;
  settings_applied: boolean;
  current_model: string | null;
}

export interface CodexHarnessStatus {
  config_path: string;
  catalog_path: string;
  configured_models: number;
  settings_applied: boolean;
  current_model: string | null;
}

/** 支持提示词与 Skill 的客户端；与后端 CustomizationClient 一一对应。 */
export type CustomizationClient = "claude" | "codex";

/** 一条提示词模板；同一客户端最多一条启用。 */
export interface PromptTemplate {
  id: string;
  name: string;
  content: string;
  enabled: boolean;
  created_at_ms: number;
  updated_at_ms: number;
}

/** 提示词页面状态：模板列表 + 目标文件位置 + 当前文件内容。 */
export interface PromptSettings {
  client: CustomizationClient;
  file_path: string;
  display_path: string;
  file_content: string | null;
  prompts: PromptTemplate[];
}

export interface PromptInput {
  id?: string | null;
  name: string;
  content: string;
  enabled: boolean;
}

export interface InstalledSkill {
  id: string;
  name: string;
  description: string | null;
  directory: string;
  enabled_claude: boolean;
  enabled_codex: boolean;
  installed_at_ms: number;
  updated_at_ms: number;
}

export interface SkillClientPaths {
  client: CustomizationClient;
  skills_path: string;
  display_path: string;
  unmanaged: string[];
}

export interface SkillSettings {
  storage_path: string;
  display_path: string;
  clients: SkillClientPaths[];
  skills: InstalledSkill[];
}

export interface SkillInstallInput {
  source_path: string;
  enabled_claude: boolean;
  enabled_codex: boolean;
}

/** 直接粘贴 `SKILL.md` 文本安装：目录名取自 front matter 的 `name`。 */
export interface SkillPasteInput {
  markdown: string;
  enabled_claude: boolean;
  enabled_codex: boolean;
}

export interface CursorRuntimeStatus {
  mismatch_count: number;
  last_detected_at_ms: number | null;
}

export interface CursorAppInfo {
  installed: boolean;
  version: string | null;
  build: string | null;
  app_root: string | null;
  executable: string | null;
  running: boolean;
  source: "bundle" | "launcher" | null;
}

export interface PortSettings {
  proxy_port: number;
  service_port: number;
}

export interface ReleaseInfo {
  version: string;
  tagName: string;
  name: string;
  publishedAt: string;
  body: string;
  prerelease: boolean;
}

export interface ExternalApiSettings {
  enabled: boolean;
  api_key: string;
}

export interface StatisticsStorage {
  call_count: number;
  trace_count: number;
}

export type StatisticsStorageScope = "details" | "all";

export type ProxyMode = "default" | "custom";

export interface ProxySettings {
  mode: ProxyMode;
  address: string;
  auth_enabled: boolean;
  username: string;
  has_password: boolean;
}

export interface ProxySettingsInput {
  mode: ProxyMode;
  address: string;
  auth_enabled: boolean;
  username: string;
  password?: string;
}

export type TabMode = "direct" | "custom" | "local";

/** TAB 路由：直连官方、转发到自定义服务，或由本机配置的模型直接生成。 */
export interface TabSettings {
  mode: TabMode;
  address: string;
  api_key: string;
  model: string;
}

export interface TabModelDiscoveryInput {
  address: string;
  api_key: string;
}

export interface DesktopSettings {
  silent_start: boolean;
  show_dock_icon: boolean;
}

export interface CommitSettings {
  model_id: string;
  prompt: string;
  prompt_locale: CommitPromptLocale;
}

export interface CommitSettingsView extends CommitSettings {
  default_prompt: string;
}

export interface RemoteStatus {
  enabled: boolean;
  cloudflared: boolean;
  cursor: boolean;
  devices: { id: string; name: string; paired_at_ms: number }[];
  relay: RelaySettings;
  public_relay: string;
  error: string | null;
}

export interface RelaySettings {
  address: string;
  token: string;
}

export interface PairingLink {
  app: PairingQr;
  web: PairingQr | null;
}

export interface PairingQr {
  link: string;
  svg: string;
}

export interface ModelPricing {
  input_per_million: number;
  output_per_million: number;
  cache_read_per_million: number;
  cache_write_per_million: number;
}

export interface TokenPricingSettings {
  input_per_million: number;
  output_per_million: number;
  cache_read_per_million: number;
  cache_write_per_million: number;
  models?: Record<string, ModelPricing>;
}

export type PluginRuntimeState = "uninitialized" | "initializing" | "ready" | "failed" | "unsupported";
export type PluginRuntimePhase = "checking" | "downloading" | "verifying" | "installing" | "validating";

export interface PluginRuntimeStatus {
  state: PluginRuntimeState;
  version: string;
  target: string | null;
  phase: PluginRuntimePhase | null;
  downloaded_bytes: number;
  total_bytes: number | null;
  error: string | null;
}

/** 插件提供的显示文本:纯字符串或 locale → 文本映射。 */
export type PluginLocalizedText = string | Record<string, string>;

export function pluginText(value: PluginLocalizedText | null | undefined, locale: string): string {
  if (!value) return "";
  if (typeof value === "string") return value;
  if (value[locale]) return value[locale];
  const language = locale.split("-")[0].toLowerCase();
  for (const [key, text] of Object.entries(value)) {
    const normalized = key.toLowerCase();
    if (normalized === language || normalized.startsWith(`${language}-`)) return text;
  }
  return value["en-US"] ?? value["en"] ?? Object.values(value)[0] ?? "";
}

export interface PluginResourceState {
  status: "ready" | "cooling" | "invalid";
  retryAtMs?: number | null;
  message?: string | null;
}

export interface PluginResourceMetric {
  id: string;
  label: PluginLocalizedText;
  unit: "percent" | "count";
  value: number;
  resetAtMs?: number | null;
}

export interface PluginResourceView {
  id: string;
  state: PluginResourceState;
  displayName: string;
  description: PluginLocalizedText | null;
  metrics: PluginResourceMetric[];
  createdAtMs: number;
}

export interface PluginAddMethod {
  type: "oauth2.0" | "oauth2.authorization-code";
  id: string;
  displayName: PluginLocalizedText;
  description: PluginLocalizedText | null;
  callback?: { port: number | null; path: string | null };
}

export interface PluginImportDescriptor {
  displayName: PluginLocalizedText;
  description: PluginLocalizedText | null;
  accept: string[];
  multiple: boolean;
}

export interface PluginResourceAction {
  id: string;
  displayName: PluginLocalizedText;
  description: PluginLocalizedText | null;
  target: "resource" | "card";
  destructive: boolean;
}

export interface PluginResourceActionField {
  id: string;
  label: PluginLocalizedText;
  value: string;
}

export interface PluginResourceActionCard {
  id: string;
  title: PluginLocalizedText;
  status: PluginLocalizedText | null;
  grantedAtMs: number | null;
  expiresAtMs: number | null;
  fields: PluginResourceActionField[];
}

export interface PluginResourceActionResult {
  title: PluginLocalizedText;
  description: PluginLocalizedText | null;
  cards: PluginResourceActionCard[];
}

export interface PluginResourceDescriptor {
  type: string;
  displayName: PluginLocalizedText;
  add: PluginAddMethod[];
  import: PluginImportDescriptor | null;
  canRefresh: boolean;
  canRemove: boolean;
  actions: PluginResourceAction[];
  resources: PluginResourceView[];
}

export interface PluginModelDescriptor {
  id: string;
  pluginId: string;
  pluginName: string;
  providerId: string;
  modelId: string;
  displayName: string;
  description: string | null;
  icon: string;
  providerType: string;
  maxOutputTokens: number | null;
  images: boolean;
  enabled: boolean;
  reasoningEfforts?: string[];
  reasoningEffort?: string | null;
}

export interface PluginProviderDescriptor {
  id: string;
  pluginId: string;
  displayName: PluginLocalizedText;
  description: PluginLocalizedText | null;
  providerType: string;
  resourceType: string | null;
  hasModels: boolean;
  configured: boolean;
  models: PluginModelDescriptor[];
}

export interface PluginDescriptor {
  id: string;
  name: string;
  version: string;
  author: string | null;
  icon: string;
  providers: PluginProviderDescriptor[];
  resources: PluginResourceDescriptor[];
}

export interface CommunityPlugin {
  id: string;
  name: string;
  summary: PluginLocalizedText | null;
  author: string | null;
  license: string | null;
  homepage: string | null;
  installedVersion: string | null;
  latestVersion: string | null;
  latestMinAppVersion: string | null;
  updateAvailable: boolean;
}

export interface PluginOAuthBegin {
  sessionId: string;
  userCode: string | null;
  verificationUrl: string;
  verificationUrlComplete: string | null;
  expiresAtMs: number;
  pollIntervalMs: number;
}

export type PluginOAuthPoll =
  | { status: "pending"; pollIntervalMs: number }
  | { status: "completed"; added: number; updated: number; modelSyncError: string | null }
  | { status: "denied"; message: string | null }
  | { status: "failed"; message: string };

export interface PluginImportFile {
  name: string;
  content: string;
}

export interface PluginImportResult {
  added: number;
  updated: number;
  warnings: string[];
  modelSyncError: string | null;
}

export function configuredPluginModels(plugins: PluginDescriptor[]): PluginModelDescriptor[] {
  return plugins.flatMap((plugin) =>
    plugin.providers.flatMap((provider) => provider.configured ? provider.models.filter((model) => model.enabled) : []));
}

export type UsageClient = "cursor" | "codex" | "claude" | "external_api";

export interface OverviewMetrics {
  llm_calls: number;
  successful_calls: number;
  failed_calls: number;
  token_usage: number;
  prompt_tokens: number;
  input_tokens: number;
  cache_read_tokens: number;
  cache_write_tokens: number;
  output_tokens: number;
  estimated_cost_usd: number;
  estimated_cache_cost_usd: number;
  input_cost_usd: number;
  output_cost_usd: number;
  cache_read_cost_usd: number;
  cache_write_cost_usd: number;
}

export type TokenUsageGranularity = "minute" | "hour" | "day";

export interface OverviewTokenUsageBucket {
  bucket_start_ms: number;
  input_tokens: number;
  cache_read_tokens: number;
  cache_write_tokens: number;
  output_tokens: number;
}

export interface Overview {
  metrics: OverviewMetrics;
  token_usage_granularity: TokenUsageGranularity;
  token_usage_series: OverviewTokenUsageBucket[];
}

export interface LlmCall {
  call_kind: "provider_llm" | "cursor_official";
  route: "local_byok" | "cursor_official" | "external_api";
  /** 发起调用的客户端。 */
  client: UsageClient;
  call_id: string;
  run_id: string;
  conversation_id: string;
  provider_call_index: number;
  model_hash: string | null;
  provider_type: string;
  provider_url: string;
  request_type: string;
  request_url: string;
  model_id: string;
  display_name: string;
  reasoning_effort: string | null;
  fast: boolean | null;
  status: string;
  finish_reason: string | null;
  created_at_ms: number;
  ttfb_ms: number | null;
  ttft_ms: number | null;
  ttfr_ms: number | null;
  duration_ms: number | null;
  input_tokens: number | null;
  output_tokens: number | null;
  total_tokens: number | null;
  cache_read_tokens: number | null;
  cache_write_tokens: number | null;
  reasoning_tokens: number | null;
  message_count: number;
  tool_count: number;
  http_status: number | null;
  error_kind: string | null;
  error_message: string | null;
  detailed: boolean;
  /** 本次调用按来源定价估算的花费（美元）。 */
  estimated_cost_usd: number | null;
}

export interface CallDetail {
  call: LlmCall;
  request: { headers: unknown; body: unknown; byte_count: number } | null;
  response_chunks: Array<{ seq: number; received_offset_ms: number; data: string; byte_count: number }>;
  cursor_trace: {
    trace: {
      request_id: string;
      conversation_id: string | null;
      route: "local_byok" | "cursor_official";
      model_id: string | null;
      status: string;
      request_bytes: number;
      response_bytes: number;
      response_event_count: number;
      http_status: number | null;
      received_at_ms: number;
      first_response_at_ms: number | null;
      finished_at_ms: number | null;
      error_message: string | null;
    };
    artifacts: Array<{
      seq: number;
      artifact_type: string;
      source: string;
      metadata: unknown;
      created_at_ms: number;
      byte_count: number;
      encoding: "utf8" | "base64";
      data: string;
    }>;
  } | null;
}

const packagedDesktop = "__TAURI_INTERNALS__" in window
  || window.location.protocol === "tauri:"
  || window.location.hostname === "tauri.localhost";
const API_ROOT = "/__byok-api__/api";

/**
 * The dev server answers unmatched paths with the SPA document, so an API call
 * made without the local management server returns HTML. Surfacing that as a
 * JSON syntax error hides the real problem.
 */
function offlineMessage() {
  return t("未连接到本地管理服务：当前地址返回的是页面而不是接口数据，请通过本地管理服务端口打开控制台");
}

function isDocument(body: string) {
  return /^\s*<(?:!doctype|html)/i.test(body);
}

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  let response: Response;
  try {
    response = await fetch(`${API_ROOT}${path}`, {
      ...init,
      headers: init?.body ? { "content-type": "application/json", ...init.headers } : init?.headers,
    });
  } catch (cause) {
    throw new Error(t("无法连接本地管理服务"), { cause });
  }
  if (!response.ok) {
    const body = await response.text();
    if (isDocument(body)) throw new Error(offlineMessage());
    let message = body;
    try {
      const parsed = JSON.parse(body) as { message?: unknown };
      if (typeof parsed.message === "string") message = parsed.message;
    } catch {
      // Plain-text errors are already suitable for display.
    }
    throw new Error(message || `${response.status} ${response.statusText}`);
  }
  if (response.status === 204) return undefined as T;
  if (!(response.headers.get("content-type") ?? "").includes("json")) throw new Error(offlineMessage());
  return response.json() as Promise<T>;
}

export const api = {
  models: () => request<Model[]>("/models"),
  createModels: (models: ModelInput[]) => request<Model[]>("/models", { method: "POST", body: JSON.stringify({ models }) }),
  reorderModels: (modelHashes: string[]) => request<Model[]>("/models/order", { method: "PUT", body: JSON.stringify({ model_hashes: modelHashes }) }),
  discoverModels: (input: ModelDiscoveryInput) => request<{ models: string[] }>("/models/discover", { method: "POST", body: JSON.stringify(input) }),
  previewV0049Models: () => request<LegacyModelImportPreview>("/models/import-v0049"),
  importV0049Models: () => request<LegacyModelImportResult>("/models/import-v0049", { method: "POST" }),
  updateModel: (hash: string, model: ModelInput) => request<Model>(`/models/${hash}`, { method: "PUT", body: JSON.stringify(model) }),
  deleteModel: (hash: string) => request<void>(`/models/${hash}`, { method: "DELETE" }),
  testModel: (hash: string, testId: string, signal?: AbortSignal) => request<ModelConnectivityResult>(`/models/${encodeURIComponent(hash)}/test/${encodeURIComponent(testId)}`, { method: "POST", signal }),
  cancelModelTest: (hash: string, testId: string) => request<void>(`/models/${encodeURIComponent(hash)}/test/${encodeURIComponent(testId)}`, { method: "DELETE" }),
  providerModels: () => request<Model[]>("/harness/provider/models"),
  providerSummary: (items: ProviderSummaryQuery[]) => request<ProviderBalance[]>("/providers/summary", { method: "POST", body: JSON.stringify({ items }) }),
  createProviderModels: (models: ModelInput[]) => request<Model[]>("/harness/provider/models", { method: "POST", body: JSON.stringify({ models }) }),
  updateProviderModel: (hash: string, model: ModelInput) => request<Model>(`/harness/provider/models/${encodeURIComponent(hash)}`, { method: "PUT", body: JSON.stringify(model) }),
  deleteProviderModel: (hash: string) => request<void>(`/harness/provider/models/${encodeURIComponent(hash)}`, { method: "DELETE" }),
  clientModels: (client: "claude" | "codex") => request<Model[]>(`/harness/${client}/models`),
  createClientModels: (client: "claude" | "codex", models: ModelInput[]) => request<Model[]>(`/harness/${client}/models`, { method: "POST", body: JSON.stringify({ models }) }),
  reorderClientModels: (client: "claude" | "codex", modelHashes: string[]) => request<Model[]>(`/harness/${client}/models/order`, { method: "PUT", body: JSON.stringify({ model_hashes: modelHashes }) }),
  updateClientModel: (client: "claude" | "codex", hash: string, model: ModelInput) => request<Model>(`/harness/${client}/models/${encodeURIComponent(hash)}`, { method: "PUT", body: JSON.stringify(model) }),
  deleteClientModel: (client: "claude" | "codex", hash: string) => request<void>(`/harness/${client}/models/${encodeURIComponent(hash)}`, { method: "DELETE" }),
  testClientModel: (client: "claude" | "codex", hash: string, testId: string, signal?: AbortSignal) => request<ModelConnectivityResult>(`/harness/${client}/models/${encodeURIComponent(hash)}/test/${encodeURIComponent(testId)}`, { method: "POST", signal }),
  promptSettings: (client: CustomizationClient) => request<PromptSettings>(`/harness/${client}/prompts`),
  savePrompt: (client: CustomizationClient, input: PromptInput) => request<PromptSettings>(`/harness/${client}/prompts`, { method: "POST", body: JSON.stringify(input) }),
  setPromptEnabled: (client: CustomizationClient, id: string, enabled: boolean) => request<PromptSettings>(`/harness/${client}/prompts/${encodeURIComponent(id)}/enabled`, { method: "PUT", body: JSON.stringify({ enabled }) }),
  deletePrompt: (client: CustomizationClient, id: string) => request<PromptSettings>(`/harness/${client}/prompts/${encodeURIComponent(id)}`, { method: "DELETE" }),
  skills: () => request<SkillSettings>("/skills"),
  installSkill: (input: SkillInstallInput) => request<SkillSettings>("/skills", { method: "POST", body: JSON.stringify(input) }),
  pasteSkill: (input: SkillPasteInput) => request<SkillSettings>("/skills/paste", { method: "POST", body: JSON.stringify(input) }),
  importSkill: (client: CustomizationClient, directory: string, enabledClaude: boolean, enabledCodex: boolean) => request<SkillSettings>(`/skills/import/${client}`, { method: "POST", body: JSON.stringify({ directory, enabled_claude: enabledClaude, enabled_codex: enabledCodex }) }),
  setSkillEnabled: (id: string, client: CustomizationClient, enabled: boolean) => request<SkillSettings>(`/skills/${encodeURIComponent(id)}/${client}`, { method: "PUT", body: JSON.stringify({ enabled }) }),
  uninstallSkill: (id: string) => request<SkillSettings>(`/skills/${encodeURIComponent(id)}`, { method: "DELETE" }),
  claudeHarness: () => request<ClaudeHarnessStatus>("/harness/claude/status"),
  claudeAppInfo: () => request<ClientAppInfo>("/harness/claude/app"),
  setClaudeEnabled: (enabled: boolean) => request<ClaudeHarnessStatus>("/harness/claude/enabled", { method: "PUT", body: JSON.stringify({ enabled }) }),
  codexHarness: () => request<CodexHarnessStatus>("/harness/codex/status"),
  codexAppInfo: () => request<ClientAppInfo>("/harness/codex/app"),
  codexRunning: () => request<{ running: boolean }>("/harness/codex/running"),
  setCodexEnabled: (enabled: boolean, terminateProcess?: boolean) => request<CodexHarnessStatus>("/harness/codex/enabled", { method: "PUT", body: JSON.stringify({ enabled, terminate_process: Boolean(terminateProcess) }) }),
  overview: (filter?: { startMs: number; endMs: number; modelHashes?: string[]; bucketMs?: number }) => {
    const params = new URLSearchParams();
    if (filter) {
      params.set("start_ms", String(filter.startMs));
      params.set("end_ms", String(filter.endMs));
      if (filter.modelHashes?.length) params.set("model_hashes", JSON.stringify(filter.modelHashes));
      if (filter.bucketMs) params.set("bucket_ms", String(filter.bucketMs));
    }
    const query = params.toString();
    return request<Overview>(`/overview${query ? `?${query}` : ""}`);
  },
  cursorHarness: () => request<CursorHarnessStatus>("/harness/cursor/status"),
  cursorRunning: () => request<{ running: boolean }>("/harness/cursor/running"),
  cursorAppInfo: () => request<CursorAppInfo>("/harness/cursor/app"),
  cursorRuntimeStatus: () => request<CursorRuntimeStatus>("/harness/cursor/runtime-status", { signal: AbortSignal.timeout(5_000) }),
  initializeCursorCa: () => request<CursorHarnessStatus>("/harness/cursor/ca/initialize", { method: "POST" }),
  plugins: () => request<PluginDescriptor[]>("/plugins"),
  communityPlugins: () => request<CommunityPlugin[]>("/plugins/community"),
  installCommunityPlugin: (id: string, version?: string) => request<PluginDescriptor>("/plugins/community/install", { method: "POST", body: JSON.stringify({ id, ...(version ? { version } : {}) }) }),
  pluginOAuthBegin: (pluginId: string, resourceType: string, methodId: string) => request<PluginOAuthBegin>(`/plugins/${encodeURIComponent(pluginId)}/resources/${encodeURIComponent(resourceType)}/add/${encodeURIComponent(methodId)}/begin`, { method: "POST" }),
  pluginOAuthPoll: (sessionId: string, signal?: AbortSignal) => request<PluginOAuthPoll>(`/plugins/oauth/${encodeURIComponent(sessionId)}/poll`, { method: "POST", signal }),
  importPluginResources: (pluginId: string, resourceType: string, files: PluginImportFile[]) => request<PluginImportResult>(`/plugins/${encodeURIComponent(pluginId)}/resources/${encodeURIComponent(resourceType)}/import`, { method: "POST", body: JSON.stringify(files) }),
  refreshPluginResource: (pluginId: string, resourceType: string, resourceId: string) => request<void>(`/plugins/${encodeURIComponent(pluginId)}/resources/${encodeURIComponent(resourceType)}/${encodeURIComponent(resourceId)}/refresh`, { method: "POST" }),
  pluginResourceAction: (pluginId: string, resourceType: string, resourceId: string, actionId: string, input: unknown = {}) => request<PluginResourceActionResult>(`/plugins/${encodeURIComponent(pluginId)}/resources/${encodeURIComponent(resourceType)}/${encodeURIComponent(resourceId)}/actions/${encodeURIComponent(actionId)}`, { method: "POST", body: JSON.stringify(input) }),
  deletePluginResource: (pluginId: string, resourceType: string, resourceId: string) => request<void>(`/plugins/${encodeURIComponent(pluginId)}/resources/${encodeURIComponent(resourceType)}/${encodeURIComponent(resourceId)}`, { method: "DELETE" }),
  syncPluginModels: (pluginId: string, providerId: string) => request<{ models: number }>(`/plugins/${encodeURIComponent(pluginId)}/providers/${encodeURIComponent(providerId)}/models/sync`, { method: "POST" }),
  setPluginModelEnabled: (pluginId: string, providerId: string, modelId: string, enabled: boolean, reasoningEffort?: string | null) => request<void>(`/plugins/${encodeURIComponent(pluginId)}/providers/${encodeURIComponent(providerId)}/models/enabled`, { method: "PUT", body: JSON.stringify({ modelId, enabled, ...(reasoningEffort !== undefined ? { reasoningEffort } : {}) }) }),
  pluginResourceExportUrl: (servicePort: number, pluginId: string, resourceType: string) => `http://127.0.0.1:${servicePort}${API_ROOT}/plugins/${encodeURIComponent(pluginId)}/resources/${encodeURIComponent(resourceType)}/export`,
  removePluginConfiguration: (pluginId: string) => request<void>(`/plugins/${encodeURIComponent(pluginId)}`, { method: "DELETE" }),
  pluginRuntime: () => request<PluginRuntimeStatus>("/plugins/runtime"),
  initializePluginRuntime: () => request<PluginRuntimeStatus>("/plugins/runtime", { method: "POST" }),
  cancelPluginRuntimeInitialization: () => request<PluginRuntimeStatus>("/plugins/runtime", { method: "DELETE" }),
  openCursorCaInstallTerminal: async (command: string) => {
    if (!packagedDesktop) throw new Error(t("请在桌面应用中打开终端安装 CA"));
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("open_terminal_with_command", { command });
  },
  copyCursorText: async (text: string) => {
    try {
      if (isTauri()) {
        const { writeText } = await import("@tauri-apps/plugin-clipboard-manager");
        await writeText(text);
      } else {
        await navigator.clipboard.writeText(text);
      }
    } catch (cause) {
      throw new Error(t("无法访问系统剪贴板，请检查应用权限"), { cause });
    }
  },
  /** 打开系统文件夹选择框；用户取消返回 `null`。 */
  pickDirectory: async (): Promise<string | null> => {
    if (!packagedDesktop) throw new Error(t("请在桌面应用中选择文件夹"));
    const { invoke } = await import("@tauri-apps/api/core");
    return (await invoke<string | null>("pick_directory")) ?? null;
  },
  setCursorEnabled: (enabled: boolean, terminateProcess?: boolean) => request<CursorHarnessStatus>("/harness/cursor/enabled", { method: "PUT", body: JSON.stringify({ enabled, terminate_process: Boolean(terminateProcess) }) }),
  calls: () => request<LlmCall[]>("/llm-calls?limit=200"),
  call: (id: string) => request<CallDetail>(`/llm-calls/${encodeURIComponent(id)}`),
  openCallDetails: async (id: string) => {
    const url = new URL(window.location.href);
    url.hash = `/calls/${encodeURIComponent(id)}`;
    await request<void>("/desktop/open-external-url", { method: "POST", body: JSON.stringify({ url: url.toString() }) });
  },
  openExternalUrl: async (url: string) => {
    if (typeof window !== "undefined") {
      try {
        window.open(url, "_blank");
      } catch {
        // ignore
      }
    }
    await request<void>("/desktop/open-external-url", { method: "POST", body: JSON.stringify({ url }) }).catch(() => undefined);
  },
  switchVersion: (version: string) => request<void>("/desktop/switch-version", { method: "POST", body: JSON.stringify({ version }) }),
  releaseHistory: () => request<ReleaseInfo[]>("/desktop/release-history"),
  observability: () => request<{ detailed: boolean }>("/settings/observability"),
  setObservability: (detailed: boolean) => request<{ detailed: boolean }>("/settings/observability", { method: "PUT", body: JSON.stringify({ detailed }) }),
  ports: () => request<PortSettings>("/settings/ports"),
  setPorts: (settings: PortSettings) => request<PortSettings>("/settings/ports", { method: "PUT", body: JSON.stringify(settings) }),
  externalApiSettings: () => request<ExternalApiSettings>("/settings/external-api"),
  setExternalApiSettings: (settings: ExternalApiSettings) => request<ExternalApiSettings>("/settings/external-api", { method: "PUT", body: JSON.stringify(settings) }),
  downloadAndroidApk: async () => {
    const url = await request<string | null>("/remote/android-apk");
    if (!url) return false;
    if (packagedDesktop) {
      await request<void>("/desktop/open-external-url", { method: "POST", body: JSON.stringify({ url }) });
    } else {
      window.location.assign(url);
    }
    return true;
  },
  remote: () => request<RemoteStatus>("/remote"),
  setRemote: (enabled: boolean) => request<RemoteStatus>("/remote", { method: "PUT", body: JSON.stringify({ enabled }) }),
  setRemoteRelay: (relay: RelaySettings) => request<RemoteStatus>("/remote/relay", { method: "PUT", body: JSON.stringify(relay) }),
  pairRemote: () => request<PairingLink>("/remote/pairing", { method: "POST" }),
  removeRemoteDevice: (id: string) => request<void>(`/remote/devices/${encodeURIComponent(id)}`, { method: "DELETE" }),
  statisticsStorage: () => request<StatisticsStorage>("/settings/storage/statistics"),
  clearStatisticsStorage: (scope: StatisticsStorageScope) => request<StatisticsStorage>("/settings/storage/statistics", { method: "DELETE", body: JSON.stringify({ scope }) }),
  proxySettings: () => request<ProxySettings>("/settings/proxy"),
  setProxySettings: (settings: ProxySettingsInput) => request<ProxySettings>("/settings/proxy", { method: "PUT", body: JSON.stringify(settings) }),
  tabSettings: () => request<TabSettings>("/settings/tab"),
  setTabSettings: (settings: TabSettings) => request<TabSettings>("/settings/tab", { method: "PUT", body: JSON.stringify(settings) }),
  discoverTabModels: (input: TabModelDiscoveryInput) => request<{ models: string[] }>("/settings/tab/models", { method: "POST", body: JSON.stringify(input) }),
  desktopSettings: () => request<DesktopSettings>("/settings/desktop"),
  setDesktopSettings: (settings: DesktopSettings) => request<DesktopSettings>("/settings/desktop", { method: "PUT", body: JSON.stringify(settings) }),
  commitSettings: (locale: Locale) => request<CommitSettingsView>("/settings/commit", { headers: { "accept-language": locale } }),
  setCommitSettings: (settings: CommitSettings) => request<CommitSettingsView>("/settings/commit", { method: "PUT", body: JSON.stringify(settings) }),
  pricingSettings: () => request<TokenPricingSettings>("/settings/pricing"),
  setPricingSettings: (settings: TokenPricingSettings) => request<TokenPricingSettings>("/settings/pricing", { method: "PUT", body: JSON.stringify(settings) }),
};
