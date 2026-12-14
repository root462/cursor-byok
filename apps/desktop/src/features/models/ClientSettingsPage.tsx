import { useCallback, useEffect, useRef, useState } from "react";
import { api, type Model } from "../../shared/api";
import { PromptSettingsPanel } from "../customization/PromptSettingsPanel";
import { SkillSettingsPanel } from "../customization/SkillSettingsPanel";
import { CursorModelCards, cursorModelGroups, type CursorModelGrouping } from "./CursorModelCards";
import type { CursorModelTestState } from "./CursorModelTestResult";
import styles from "./CursorSettings.module.scss";
import { PageContent } from "../../shell/layout/PageContent";
import { ConfirmDialog } from "../../shared/ui/ConfirmDialog";
import controls from "../../shared/ui/Controls.module.scss";
import { Icon } from "../../shared/ui/Icon";
import { Modal } from "../../shared/ui/Modal";
import { Switch } from "../../shared/ui/Switch";
import { TooltipTrigger } from "../../shared/ui/TooltipTrigger";
import { menuProvidersIcon, promptsIcon, skillsIcon } from "../../shared/ui/icons";
import { useMessage } from "../../shared/ui/message";
import { PageActions } from "../../shell/PageActions";
import { appStore, useAppStore } from "../../shared/store/appStore";
import { ProviderModelPicker } from "../providers/ProviderModelPicker";

import { useModelDrag } from "./ModelDrag";
import { modelClients, type ModelClient } from "./modelCopy";

export type ClientTarget = Exclude<ModelClient, "cursor">;

type ClientSettingsPageProps = {
  client: ClientTarget;
};

export function ClientSettingsPage({ client }: ClientSettingsPageProps) {
  const { claudeHarness, codexHarness } = useAppStore();
  const [models, setModels] = useState<Model[]>([]);
  const [loading, setLoading] = useState(false);
  const message = useMessage();
  const { copyRevision } = useModelDrag();
  const modelCopyRevision = copyRevision[client];
  const modelLoadId = useRef(0);
  const [pickerOpen, setPickerOpen] = useState(false);
  const [deleting, setDeleting] = useState<Model | null>(null);
  const [testingModelHashes, setTestingModelHashes] = useState<Set<string>>(() => new Set());
  const [modelTestResults, setModelTestResults] = useState<Map<string, CursorModelTestState>>(() => new Map());
  const [batchTesting, setBatchTesting] = useState(false);
  const [grouping, setGrouping] = useState<CursorModelGrouping>("flat");
  const [pendingTakeover, setPendingTakeover] = useState<"enable" | "disable" | null>(null);
  /** 右侧工具条打开的附属面板：提示词或 Skill。 */
  const [panel, setPanel] = useState<"prompts" | "skills" | null>(null);
  const activeModelTests = useRef(new Map<string, { testId: string; controller: AbortController; cancelling: boolean }>());

  const isClaude = client === "claude";
  const clientName = modelClients[client];
  const harness = isClaude ? claudeHarness : codexHarness;
  const takenOver = harness?.settings_applied ?? false;
  const takeoverLabel = takenOver ? t("关闭接管 {name}", { name: clientName }) : t("开启接管 {name}", { name: clientName });

  const loadModels = useCallback(async () => {
    const loadId = ++modelLoadId.current;
    setLoading(true);
    try {
      const list = await api.clientModels(client);
      if (loadId === modelLoadId.current) setModels(list);
    } catch (cause) {
      if (loadId === modelLoadId.current) message(errorText(cause));
    } finally {
      if (loadId === modelLoadId.current) setLoading(false);
    }
  }, [client, message]);

  useEffect(() => {
    void loadModels();
  }, [loadModels, modelCopyRevision]);

  const testTargets = models.map((model) => ({ model_hash: model.model_hash, display_name: model.display_name }));
  const providerGroups = cursorModelGroups(models, "provider");
  const typeGroups = cursorModelGroups(models, "type");
  const canGroupByProvider = providerGroups.length > 1;
  const canGroupByType = typeGroups.length > 1;

  useEffect(() => {
    if ((grouping === "provider" && !canGroupByProvider) || (grouping === "type" && !canGroupByType)) {
      setGrouping("flat");
    }
  }, [canGroupByProvider, canGroupByType, grouping]);

  const cancelModelTest = async (modelHash: string) => {
    const active = activeModelTests.current.get(modelHash);
    if (!active || active.cancelling) return;
    active.cancelling = true;
    active.controller.abort();
    try {
      await api.cancelModelTest(modelHash, active.testId);
    } catch (cause) {
      message(t("取消测试失败：{error}", { error: errorText(cause) }), { duration: 5000 });
    }
  };

  const cancelAllModelTests = async () => {
    await Promise.all([...activeModelTests.current.keys()].map((modelHash) => cancelModelTest(modelHash)));
  };

  const testModel = async (model: { model_hash: string; display_name: string }, notify: "result" | "progress" | false = "result"): Promise<"success" | "failure" | "cancelled"> => {
    if (activeModelTests.current.has(model.model_hash)) {
      await cancelModelTest(model.model_hash);
      return "cancelled";
    }
    const active = { testId: crypto.randomUUID(), controller: new AbortController(), cancelling: false };
    activeModelTests.current.set(model.model_hash, active);
    setTestingModelHashes((current) => new Set(current).add(model.model_hash));
    const notificationId = `model-test-${active.testId}`;
    if (notify === "progress") message(t("正在测试模型 {model}…", { model: model.display_name }), { id: notificationId, loading: true });
    try {
      const result = await api.testClientModel(client, model.model_hash, active.testId, active.controller.signal);
      setModelTestResults((current) => new Map(current).set(model.model_hash, { status: "success", result }));
      if (notify) message(t("模型 {model} 连通性测试成功（{duration} ms）", { model: model.display_name, duration: result.duration_ms }), { id: notificationId });
      return "success";
    } catch (cause) {
      if (active.cancelling || active.controller.signal.aborted) {
        setModelTestResults((current) => new Map(current).set(model.model_hash, { status: "cancelled" }));
        if (notify) message(t("测试已取消"), { id: notificationId });
        return "cancelled";
      }
      const error = errorText(cause);
      setModelTestResults((current) => new Map(current).set(model.model_hash, { status: "error", error }));
      if (notify) message(t("连通性测试失败：{error}", { error }), { id: notificationId, duration: 5000 });
      return "failure";
    } finally {
      if (activeModelTests.current.get(model.model_hash) === active) activeModelTests.current.delete(model.model_hash);
      setTestingModelHashes((current) => {
        const next = new Set(current);
        next.delete(model.model_hash);
        return next;
      });
    }
  };

  const testAllModels = async () => {
    if (!testTargets.length || batchTesting) return;
    setBatchTesting(true);
    try {
      const results = await Promise.all(testTargets.map((model) => testModel(model, false)));
      const successful = results.filter((result) => result === "success").length;
      const failed = results.filter((result) => result === "failure").length;
      const cancelled = results.filter((result) => result === "cancelled").length;
      message(cancelled > 0
        ? t("连通性测试已取消：成功 {successful}，失败 {failed}", { successful, failed })
        : failed === 0
          ? t("全部 {count} 个模型连通性测试成功", { count: testTargets.length })
          : t("连通性测试完成：成功 {successful}，失败 {failed}", { successful, failed }),
      { duration: failed === 0 && cancelled === 0 ? 2400 : 5000 });
    } finally {
      setBatchTesting(false);
    }
  };

  const applyTakeover = async (enabled: boolean, terminateProcess = false) => {
    try {
      if (isClaude) await appStore.setClaudeEnabled(enabled);
      else await appStore.setCodexEnabled(enabled, terminateProcess);
      message(enabled ? t("{name} 已接管", { name: clientName }) : t("{name} 已恢复默认配置", { name: clientName }));
    } catch (cause) {
      message(errorText(cause));
    }
  };

  const toggleTakeover = async (enabled: boolean) => {
    if (enabled && models.length === 0) {
      message(t("请先添加至少一个模型配置后再开启接管"));
      return;
    }
    if (!isClaude) {
      // Codex 只在启动时读配置：切换接管都要退出这个进程才会生效。
      // 开启时退出后自动重开，关闭时只退出、由用户自己决定何时再启动。
      // 这个探测本身约 10ms；真正慢的退出与重启已经挪到后端后台任务。
      try {
        const { running } = await api.codexRunning();
        if (running) {
          setPendingTakeover(enabled ? "enable" : "disable");
          return;
        }
      } catch {
        // ignore check failure
      }
    }
    await applyTakeover(enabled);
  };

  const list = <CursorModelCards
    client={client}
    models={models}
    grouping={grouping}
    disabled={loading}
    testingModelHashes={testingModelHashes}
    testResults={modelTestResults}
    onTest={(model) => void testModel(model)}
    onDelete={setDeleting}
    onReorder={(hashes) => {
      void api.reorderClientModels(client, hashes).then(() => loadModels()).catch((cause) => message(errorText(cause)));
    }}
  />;

  const content = <div className={styles.page}>
    {models.length > 0 ? list : (
      <div className={styles.gate}>
        <strong>{t("还没有可供 {name} 使用的模型", { name: clientName })}</strong>
        <span>{isClaude ? t("从供应商模型库选择模型后即可接管 Claude CLI。") : t("从供应商模型库选择模型后即可接管 Codex Desktop。")}</span>
        <div className={styles.gateActions}>
          <button className={controls.primary} disabled={loading} onClick={() => setPickerOpen(true)}>{t("从供应商选择")}</button>
        </div>
      </div>
    )}
  </div>;

  const activeGroups = grouping === "provider" ? providerGroups : typeGroups;
  const estimatedModelHeight = grouping === "flat"
    ? Math.max(380, Math.ceil(models.length / 3) * 196)
    : Math.max(380, activeGroups.reduce((height, group) => height + 60 + group.models.length * 56, 0) + Math.max(0, activeGroups.length - 1) * 20);

  return <>
    <PageActions position="left">
      <div className={styles.takeoverActions}>
        <span className={styles.takeoverStatus}>{takenOver ? t("已接管") : t("未接管")}</span>
        <TooltipTrigger label={takeoverLabel}>
          <Switch
            className={styles.takeoverSwitch}
            checked={takenOver}
            disabled={loading}
            label={takeoverLabel}
            onChange={(enabled) => void toggleTakeover(enabled)}
          />
        </TooltipTrigger>
        {testTargets.length > 0 && <>
          <span className={styles.actionDivider} aria-hidden="true" />
          <div className={styles.groupActions} role="group" aria-label={t("操作")}>
            <button type="button" aria-pressed={grouping === "flat"} onClick={() => setGrouping("flat")}>{t("默认平铺")}</button>
            {canGroupByProvider && <button type="button" aria-pressed={grouping === "provider"} onClick={() => setGrouping("provider")}>{t("按供应商")}</button>}
            {canGroupByType && <button type="button" aria-pressed={grouping === "type"} onClick={() => setGrouping("type")}>{t("按类型")}</button>}
          </div>
          <button className={styles.batchAction} type="button" disabled={loading || (!batchTesting && testingModelHashes.size > 0)} onClick={() => void (batchTesting ? cancelAllModelTests() : testAllModels())}>{batchTesting ? t("取消全部测试") : t("一键测试")}</button>
        </>}
      </div>
    </PageActions>
    <PageActions>
      <TooltipTrigger label={t("提示词")}>
        <button className={`${controls.iconButton} ${styles.toolbarIcon}`} aria-label={t("提示词")} onClick={() => setPanel("prompts")}>
          <Icon icon={promptsIcon} size="1.1em" />
        </button>
      </TooltipTrigger>
      <TooltipTrigger label="Skill">
        <button className={`${controls.iconButton} ${styles.toolbarIcon}`} aria-label="Skill" onClick={() => setPanel("skills")}>
          <Icon icon={skillsIcon} size="1.1em" />
        </button>
      </TooltipTrigger>
      <span className={styles.actionDivider} aria-hidden="true" />
      <TooltipTrigger label={t("从供应商选择模型")}><button className={`${controls.iconButton} ${styles.toolbarIcon}`} aria-label={t("从供应商选择模型")} disabled={loading} onClick={() => setPickerOpen(true)}><Icon icon={menuProvidersIcon} size="1.1em" /></button></TooltipTrigger>
    </PageActions>
    <PageContent sections={[
      { key: `${client}-settings`, estimatedHeight: estimatedModelHeight + 120, content },
    ]} />
    <Modal open={panel === "prompts"} wide fullHeight title={t("提示词")} closeLabel={t("完成")} closeVariant="primary" onClose={() => setPanel(null)}>
      <PromptSettingsPanel client={client} />
    </Modal>
    <Modal open={panel === "skills"} fullHeight title="Skill" closeLabel={t("完成")} closeVariant="primary" onClose={() => setPanel(null)}>
      <SkillSettingsPanel client={client} />
    </Modal>
    <ConfirmDialog open={deleting !== null} title={t("删除模型")} cancelLabel={t("取消")} confirmLabel={t("删除")} onCancel={() => setDeleting(null)} onConfirm={() => {
      if (deleting) {
        void api.deleteClientModel(client, deleting.model_hash).then(() => loadModels()).catch((cause) => message(errorText(cause)));
      }
      setDeleting(null);
    }}><p>{t("确定删除这个模型吗？")}</p></ConfirmDialog>
    <ProviderModelPicker
      open={pickerOpen}
      target={client}
      existing={models}
      onClose={() => setPickerOpen(false)}
      onSaved={async () => {
        await loadModels();
        await appStore.refresh();
      }}
    />
    <ConfirmDialog
      open={pendingTakeover !== null}
      title={pendingTakeover === "disable" ? t("关闭接管 {name}？", { name: clientName }) : t("开启接管 {name}？", { name: clientName })}
      cancelLabel={t("否")}
      confirmLabel={t("是")}
      onCancel={() => setPendingTakeover(null)}
      onConfirm={() => {
        const enabled = pendingTakeover === "enable";
        setPendingTakeover(null);
        void applyTakeover(enabled, true);
      }}
    >
      <p>{pendingTakeover === "disable"
        ? t("检测到 {name} 正在运行，关闭接管将会退出该应用。是否确认关闭接管并退出？", { name: clientName })
        : t("检测到 {name} 正在运行，且它只在启动时读取配置。是否确认接管并重启该应用？", { name: clientName })}</p>
    </ConfirmDialog>
  </>;
}

function errorText(cause: unknown) {
  return cause instanceof Error ? cause.message : String(cause);
}
