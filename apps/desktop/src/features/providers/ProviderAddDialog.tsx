import { useState } from "react";
import { api, type Model, type ModelInput } from "../../shared/api";
import { appStore } from "../../shared/store/appStore";
import { ConfirmDialog } from "../../shared/ui/ConfirmDialog";
import { Modal } from "../../shared/ui/Modal";
import { useMessage } from "../../shared/ui/message";
import {
  autoProtocol,
  azurePlan,
  defaultProtocol,
  isProviderModel,
  planProtocols,
  protocolEndpoint,
  providerModelCount,
  vendorWebsite,
  type ProviderPlan,
  type ProviderProtocol,
  type ProviderVendor,
} from "./providerCatalog";
import { ProviderAccountSection } from "./ProviderAccountSection";
import { ProviderEndpointsSection, type ProbeResult } from "./ProviderEndpointsSection";
import { ProviderIcon } from "./ProviderIcon";
import { ProviderIdentityFields } from "./ProviderIdentityFields";
import { ProviderModelsSection } from "./ProviderModelsSection";
import styles from "./ProviderEditor.module.scss";

function normalizeUrl(value: string): string {
  return value.trim().replace(/\/+$/, "").toLowerCase();
}

function probeTarget(plan: ProviderPlan, protocol: ProviderProtocol): {
  baseUrl: string;
  type: "openai" | "anthropic";
  protocol: ProviderProtocol;
} | null {
  const endpoint = protocolEndpoint(plan, protocol);
  if (!endpoint) return null;
  return {
    baseUrl: endpoint.baseUrl,
    type: protocol === "anthropic" ? "anthropic" : "openai",
    protocol,
  };
}

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

type ProbeOutcome =
  | { proto: ProviderProtocol; ok: true; latencyMs: number; models: string[] }
  | { proto: ProviderProtocol; ok: false; error: string };

async function probeProtocols(plan: ProviderPlan, apiKey: string): Promise<ProbeOutcome[]> {
  const targets = planProtocols(plan)
    .map((proto) => ({ proto, target: probeTarget(plan, proto) }))
    .filter((item): item is { proto: ProviderProtocol; target: NonNullable<ReturnType<typeof probeTarget>> } => item.target !== null);
  return Promise.all(targets.map(async ({ proto, target }) => {
    const started = performance.now();
    try {
      const result = await api.discoverModels({
        type: target.type,
        base_url: target.baseUrl,
        api_key: apiKey,
        custom_headers_enabled: false,
        custom_headers: {},
      });
      return { proto, ok: true as const, latencyMs: Math.round(performance.now() - started), models: result.models };
    } catch (cause) {
      return { proto, ok: false as const, error: errorText(cause) };
    }
  }));
}

function probeStates(outcomes: ProbeOutcome[]): Partial<Record<ProviderProtocol, ProbeResult>> {
  const states: Partial<Record<ProviderProtocol, ProbeResult>> = {};
  for (const result of outcomes) {
    states[result.proto] = result.ok
      ? { state: "ok", latencyMs: result.latencyMs }
      : { state: "failed", error: result.error };
  }
  return states;
}

function hostnameOf(value: string | undefined): string {
  if (!value) return "";
  try {
    return new URL(value).hostname;
  } catch {
    return "";
  }
}

function modelIdentity(baseUrl: string, type: ModelInput["type"], modelId: string): string {
  return `${normalizeUrl(baseUrl)}|${type}|${modelId}`;
}

function modelToInput(model: Model): ModelInput {
  return {
    sort_order: model.sort_order,
    display_name: model.display_name,
    group_name: model.group_name,
    type: model.type,
    base_url: model.base_url,
    use_full_url: model.use_full_url,
    api_key: model.api_key,
    tooltip_data: model.tooltip_data,
    model_id: model.model_id,
    reasoning_effort: model.reasoning_effort,
    openai_endpoint: model.openai_endpoint,
    openai_extra_params_enabled: model.openai_extra_params_enabled,
    openai_extra_params: model.openai_extra_params,
    custom_headers_enabled: model.custom_headers_enabled,
    custom_headers: model.custom_headers,
    anthropic_extra_params_enabled: model.anthropic_extra_params_enabled,
    anthropic_extra_params: model.anthropic_extra_params,
    context_window_tokens: model.context_window_tokens,
    max_completion_tokens: model.max_completion_tokens,
    anthropic_max_tokens: model.anthropic_max_tokens,
    anthropic_thinking_effort: model.anthropic_thinking_effort,
    thinking_budget_tokens: model.thinking_budget_tokens,
  };
}

function buildModelInputs(
  modelIds: string[],
  { group, type, endpoint, lastSortOrder, apiKey }: {
    group: string;
    type: ModelInput["type"];
    endpoint: NonNullable<ReturnType<typeof protocolEndpoint>>;
    lastSortOrder: number;
    apiKey: string;
  },
): ModelInput[] {
  return modelIds.map((id, index) => ({
    sort_order: lastSortOrder + index + 1,
    display_name: id,
    group_name: group,
    type,
    base_url: endpoint.baseUrl,
    use_full_url: endpoint.useFullUrl,
    api_key: apiKey,
    tooltip_data: group,
    model_id: id,
    reasoning_effort: null,
    openai_endpoint: endpoint.openaiEndpoint,
    openai_extra_params_enabled: false,
    openai_extra_params: {},
    custom_headers_enabled: false,
    custom_headers: {},
    anthropic_extra_params_enabled: false,
    anthropic_extra_params: {},
    context_window_tokens: null,
    max_completion_tokens: null,
    anthropic_max_tokens: null,
    anthropic_thinking_effort: null,
    thinking_budget_tokens: null,
  }));
}

export function ProviderAddDialog({ vendor, models, onClose }: {
  vendor: ProviderVendor;
  models: Model[];
  onClose: () => void;
}) {
  const message = useMessage();
  const existing = models.filter((model) => isProviderModel(vendor, model));
  const existingKey = existing.find((model) => model.api_key.trim())?.api_key ?? "";
  const existingModelIds = [...new Set(existing.map((model) => model.model_id))];
  const [groupName, setGroupName] = useState(() => existing.find((model) => model.group_name?.trim())?.group_name?.trim() || vendor.name);
  const [planId, setPlanId] = useState(vendor.plans[0]?.id ?? "");
  const [protocol, setProtocol] = useState<ProviderProtocol | null>(() => {
    const saved = existing[0];
    if (!saved) return null;
    if (saved.type === "anthropic") return "anthropic";
    return saved.openai_endpoint.includes("/v1/responses") ? "openai-responses" : "openai-chat";
  });
  const [azureEndpoint, setAzureEndpoint] = useState(() => vendor.requiresEndpoint ? existing[0]?.base_url ?? "" : "");
  const [apiKey, setApiKey] = useState(existingKey);
  const [keyEditing, setKeyEditing] = useState(() => !existingKey);
  const [discovered, setDiscovered] = useState<string[]>(existingModelIds);
  const [selected, setSelected] = useState<Set<string>>(() => new Set(existingModelIds));
  const [autoSelect, setAutoSelect] = useState(true);
  const [discovering, setDiscovering] = useState(false);
  const [testing, setTesting] = useState(false);
  const [probes, setProbes] = useState<Partial<Record<ProviderProtocol, ProbeResult>>>({});
  const [saving, setSaving] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const [deleting, setDeleting] = useState(false);

  const listedPlan: ProviderPlan | null = vendor.plans.find((item) => item.id === planId) ?? vendor.plans[0] ?? null;
  const plan = vendor.requiresEndpoint
    ? (azureEndpoint.trim() ? azurePlan(azureEndpoint) : null)
    : listedPlan;
  const protocols = plan ? planProtocols(plan) : [];
  const activeProtocol = protocol && protocols.includes(protocol)
    ? protocol
    : plan
      ? defaultProtocol(plan)
      : null;
  const endpoint = plan && activeProtocol ? protocolEndpoint(plan, activeProtocol) : null;
  const target = plan && activeProtocol ? probeTarget(plan, activeProtocol) : null;
  const configured = providerModelCount(vendor, models);
  const website = vendorWebsite(vendor, plan);
  const canSubmit = Boolean(apiKey.trim() && endpoint && selected.size > 0);
  const canRequest = Boolean(target && apiKey.trim());

  const toggle = (id: string) => {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(id)) next.delete(id);
      else next.add(id);
      return next;
    });
  };

  const addModel = (id: string) => {
    setDiscovered((current) => current.includes(id) ? current : [...current, id]);
    setSelected((current) => new Set(current).add(id));
  };

  const selectAll = () => setSelected(new Set(discovered));
  const selectNone = () => setSelected(new Set());

  const resetProbes = () => setProbes({});

  const clearModels = () => {
    setDiscovered([]);
    setSelected(new Set());
    resetProbes();
  };

  const changePlan = (value: string) => {
    setPlanId(value);
    setProtocol(null);
    clearModels();
  };

  const changeAzureEndpoint = (value: string) => {
    setAzureEndpoint(value);
    setProtocol(null);
    clearModels();
  };

  const changeApiKey = (value: string) => {
    setApiKey(value);
    resetProbes();
  };

  const clearApiKey = () => {
    setApiKey("");
    setKeyEditing(true);
    resetProbes();
  };

  const deleteApiKey = async () => {
    setDeleting(true);
    const deleted = existing.length ? await appStore.deleteProviderModels(existing.map((model) => model.model_hash)) : true;
    setDeleting(false);
    setConfirmDelete(false);
    if (!deleted) return;
    clearApiKey();
    if (existing.length) message(t("已删除 API Key"));
  };

  const requestDeleteApiKey = () => {
    if (existing.length) setConfirmDelete(true);
    else clearApiKey();
  };

  const applyProbes = (outcomes: ProbeOutcome[], currentPlan: ProviderPlan) => {
    setProbes((current) => ({ ...current, ...probeStates(outcomes) }));
    const working = outcomes.filter((outcome) => outcome.ok).map((outcome) => outcome.proto);
    if (working.length) setProtocol(autoProtocol(currentPlan, working, activeProtocol));
  };

  const sanitizedKey = () => apiKey.trim();

  const runDiscovery = async () => {
    if (!apiKey.trim()) {
      message(t("请先填写 API Key"));
      return;
    }
    if (!plan) return;
    setDiscovering(true);
    setProbes((current) => {
      const next = { ...current };
      for (const proto of protocols) next[proto] = { state: "testing" };
      return next;
    });
    try {
      const outcomes = await probeProtocols(plan, sanitizedKey());
      applyProbes(outcomes, plan);
      const working = outcomes.filter((outcome) => outcome.ok);
      if (!working.length) {
        const error = outcomes.find((outcome) => !outcome.ok)?.error ?? "";
        message(t("获取模型失败，请手动填写模型 ID：{error}", { error }), { duration: 6_000 });
        return;
      }
      const models = [...new Set(working.flatMap((outcome) => outcome.models))];
      setDiscovered((current) => [...new Set([...current, ...models])]);
      if (!models.length) {
        message(t("没有找到模型，请手动填写模型 ID"));
        return;
      }
      if (autoSelect) setSelected((current) => new Set([...current, ...models]));
    } finally {
      setDiscovering(false);
    }
  };

  const runTests = async () => {
    if (!apiKey.trim()) {
      message(t("请先填写 API Key"));
      return;
    }
    if (!plan) return;
    setTesting(true);
    setProbes((current) => {
      const next = { ...current };
      for (const proto of protocols) next[proto] = { state: "testing" };
      return next;
    });
    try {
      const outcomes = await probeProtocols(plan, sanitizedKey());
      applyProbes(outcomes, plan);
      const okCount = outcomes.filter((outcome) => outcome.ok).length;
      message(
        okCount === outcomes.length
          ? t("端点测试完成：{count} 个协议可用", { count: okCount })
          : t("端点测试完成：{ok} 个协议可用，{fail} 个失败", { ok: okCount, fail: outcomes.length - okCount }),
        okCount === outcomes.length ? undefined : { duration: 6_000 },
      );
    } finally {
      setTesting(false);
    }
  };

  const save = async () => {
    if (!endpoint || !activeProtocol) return;
    if (!apiKey.trim()) {
      message(t("请先填写 API Key"));
      return;
    }
    const modelIds = [...selected];
    if (!modelIds.length) {
      message(t("请先选择或填写模型 ID"));
      return;
    }
    const group = groupName.trim() || vendor.name;
    const type = activeProtocol === "anthropic" ? "anthropic" : "openai";
    const key = apiKey.trim();
    const byIdentity = new Map(existing.map((model) => [modelIdentity(model.base_url, model.type, model.model_id), model]));
    const updates: { hash: string; model: ModelInput }[] = [];
    const fresh: string[] = [];
    const kept = new Set<string>();
    for (const id of modelIds) {
      const current = byIdentity.get(modelIdentity(endpoint.baseUrl, type, id));
      if (!current) {
        fresh.push(id);
        continue;
      }
      kept.add(current.model_hash);
      updates.push({
        hash: current.model_hash,
        model: {
          ...modelToInput(current),
          group_name: group,
          tooltip_data: group,
          type,
          base_url: endpoint.baseUrl,
          use_full_url: endpoint.useFullUrl,
          api_key: key,
          openai_endpoint: endpoint.openaiEndpoint,
        },
      });
    }
    const deletes = existing.filter((model) => !kept.has(model.model_hash)).map((model) => model.model_hash);
    const lastSortOrder = models.reduce((max, model) => Math.max(max, model.sort_order), 0);
    const creates = buildModelInputs(fresh, { group, type, endpoint, lastSortOrder, apiKey: key });
    setSaving(true);
    try {
      const saved = await appStore.saveProviderModels(updates, creates, deletes);
      if (saved) {
        message(t("已保存 {count} 个模型", { count: modelIds.length }));
        onClose();
      }
    } finally {
      setSaving(false);
    }
  };

  const websiteHost = hostnameOf(website ?? undefined);

  return <>
    <Modal
      open
    title={<span className={styles.headerTitle}>
      <span className={styles.headerIcon}><ProviderIcon icon={vendor.icon} size={20} /></span>
      <span className={styles.headerName}>{vendor.name}</span>
      {website && <button
        type="button"
        className={styles.headerLink}
        onClick={() => void api.openExternalUrl(website)}
      >
        {websiteHost}
        <span aria-hidden="true">↗</span>
      </button>}
      {configured > 0 && <span className={styles.headerDot} title={t("已配置 {count} 个模型", { count: configured })} />}
    </span>}
    onClose={onClose}
    onSubmit={() => void save()}
    submitLabel={t("保存")}
    closeLabel={t("取消")}
    busy={saving}
    submitDisabled={!canSubmit}
  >
    <div className={styles.editor} data-provider-editor>
      <ProviderIdentityFields name={groupName} id={vendor.id} onNameChange={setGroupName} />
      <ProviderAccountSection
        plans={vendor.plans}
        planId={planId}
        onPlanChange={changePlan}
        requiresEndpoint={vendor.requiresEndpoint}
        azureEndpoint={azureEndpoint}
        onAzureEndpointChange={changeAzureEndpoint}
        apiKey={apiKey}
        keyEditing={keyEditing}
        onKeyEditingChange={setKeyEditing}
        onApiKeyChange={changeApiKey}
        onDeleteKey={requestDeleteApiKey}
      />
      <ProviderModelsSection
        models={discovered}
        selected={selected}
        configured={configured}
        discovering={discovering}
        canDiscover={canRequest}
        autoSelect={autoSelect}
        onAutoSelectChange={setAutoSelect}
        onDiscover={() => void runDiscovery()}
        onToggle={toggle}
        onSelectAll={selectAll}
        onSelectNone={selectNone}
        onClear={clearModels}
        onAdd={addModel}
      />
      <ProviderEndpointsSection
        plan={plan}
        protocols={protocols}
        selectedProtocol={activeProtocol}
        probes={probes}
        testing={testing}
        canTest={canRequest}
        onTest={() => void runTests()}
      />
    </div>
  </Modal>
    <ConfirmDialog
      open={confirmDelete}
      title={t("删除 API Key？")}
      busy={deleting}
      cancelLabel={t("取消")}
      confirmLabel={t("删除")}
      onCancel={() => setConfirmDelete(false)}
      onConfirm={() => void deleteApiKey()}
    >
      <p>{t("将同时移除该供应商下已保存的 {count} 个模型，且无法恢复。", { count: existing.length })}</p>
    </ConfirmDialog>
  </>;
}