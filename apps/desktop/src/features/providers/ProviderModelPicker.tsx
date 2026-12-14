import { useEffect, useMemo, useState } from "react";
import { api, type Model } from "../../shared/api";
import { appStore } from "../../shared/store/appStore";
import { Button } from "../../shared/ui/Button";
import { Modal } from "../../shared/ui/Modal";
import { useMessage } from "../../shared/ui/message";
import type { ModelClient } from "../models/modelCopy";
import { modelClients, modelInput } from "../models/modelCopy";
import styles from "./ProviderModelPicker.module.scss";

type ProviderModelPickerProps = {
  open: boolean;
  target: ModelClient;
  existing: Model[];
  onClose: () => void;
  onSaved: () => void | Promise<void>;
};

type CatalogGroup = {
  key: string;
  label: string;
  models: Model[];
};

function groupLabel(model: Model): string {
  const named = model.group_name?.trim();
  if (named) return named;
  try {
    return new URL(model.base_url).hostname;
  } catch {
    return model.type === "anthropic" ? "Anthropic" : "OpenAI";
  }
}

function groupCatalog(models: Model[]): CatalogGroup[] {
  const groups = new Map<string, CatalogGroup>();
  for (const model of models) {
    const label = groupLabel(model);
    const existing = groups.get(label);
    if (existing) existing.models.push(model);
    else groups.set(label, { key: label, label, models: [model] });
  }
  return [...groups.values()]
    .map((group) => ({ ...group, models: group.models.sort((a, b) => a.display_name.localeCompare(b.display_name)) }))
    .sort((a, b) => a.label.localeCompare(b.label));
}

export function ProviderModelPicker({ open, target, existing, onClose, onSaved }: ProviderModelPickerProps) {
  const message = useMessage();
  const [models, setModels] = useState<Model[]>([]);
  const [selected, setSelected] = useState<Set<string>>(() => new Set());
  const [loading, setLoading] = useState(false);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (!open) return;
    setSelected(new Set());
    setLoading(true);
    api.providerModels()
      .then(setModels)
      .catch((cause) => message(cause instanceof Error ? cause.message : String(cause)))
      .finally(() => setLoading(false));
  }, [message, open]);

  const existingHashes = useMemo(() => new Set(existing.map((model) => model.model_hash)), [existing]);
  const available = models.filter((model) => !existingHashes.has(model.model_hash));
  const groups = groupCatalog(models);
  const toggle = (model: Model) => {
    setSelected((current) => {
      const next = new Set(current);
      if (next.has(model.model_hash)) next.delete(model.model_hash);
      else next.add(model.model_hash);
      return next;
    });
  };

  const save = async () => {
    const chosen = models.filter((model) => selected.has(model.model_hash));
    if (!chosen.length) return;
    const lastOrder = existing.reduce((max, model) => Math.max(max, model.sort_order), 0);
    const inputs = chosen.map((model, index) => ({ ...modelInput(model), sort_order: lastOrder + index + 1 }));
    setSaving(true);
    try {
      const created = target === "cursor"
        ? await appStore.createModels(inputs)
        : await api.createClientModels(target, inputs);
      if (!created) {
        message(appStore.getSnapshot().error || t("添加失败"));
        return;
      }
      message(t("已为 {name} 添加 {count} 个模型", { name: modelClients[target], count: created.length }));
      await onSaved();
      onClose();
    } catch (cause) {
      message(cause instanceof Error ? cause.message : String(cause));
    } finally {
      setSaving(false);
    }
  };

  return <Modal
    open={open}
    wide
    title={t("从供应商选择模型")}
    busy={loading || saving}
    submitLabel={t("添加所选")}
    submitDisabled={selected.size === 0}
    onClose={onClose}
    onSubmit={() => void save()}
  >
    <div className={styles.picker}>
      <div className={styles.toolbar}>
        <Button size="small" disabled={!available.length} onClick={() => setSelected(new Set(available.map((model) => model.model_hash)))}>{t("全选")}</Button>
        <Button size="small" disabled={!selected.size} onClick={() => setSelected(new Set())}>{t("全不选")}</Button>
        <span className={styles.count}>{t("已选 {count} / {total}", { count: selected.size, total: available.length })}</span>
      </div>
      <p className={styles.hint}>{t("模型由供应商页面统一维护；这里只选择 {name} 要使用的模型。", { name: modelClients[target] })}</p>
      {groups.length === 0 && !loading
        ? <p className={styles.empty}>{t("供应商模型库还是空的。请先到供应商页面添加模型。")}</p>
        : <div className={styles.groups}>
            {groups.map((group) => <section className={styles.group} key={group.key}>
              <header className={styles.groupHeader}>
                <strong>{group.label}</strong>
                <span>{group.models.length}</span>
              </header>
              <div className={styles.rows}>
                {group.models.map((model) => {
                  const added = existingHashes.has(model.model_hash);
                  const checked = selected.has(model.model_hash);
                  return <label key={model.model_hash} className={`${styles.row} ${checked ? styles.rowSelected : ""} ${added ? styles.rowAdded : ""}`}>
                    <input type="checkbox" checked={added || checked} disabled={added || saving} onChange={() => toggle(model)} />
                    <span className={styles.name}>{model.display_name}</span>
                    <span className={styles.modelId}>{model.model_id}</span>
                    <span className={styles.tag}>{added ? t("已添加") : model.type === "anthropic" ? "Anthropic" : "OpenAI"}</span>
                  </label>;
                })}
              </div>
            </section>)}
          </div>}
    </div>
  </Modal>;
}
