import { useState } from "react";
import { Checkbox } from "../../shared/ui/Checkbox";
import { TextInput } from "../../shared/ui/FormControls";
import styles from "./ProviderEditor.module.scss";

export function ProviderModelsSection({
  models,
  selected,
  configured,
  discovering,
  canDiscover,
  autoSelect,
  onAutoSelectChange,
  onDiscover,
  onToggle,
  onSelectAll,
  onSelectNone,
  onClear,
  onAdd,
}: {
  models: string[];
  selected: Set<string>;
  configured: number;
  discovering: boolean;
  canDiscover: boolean;
  autoSelect: boolean;
  onAutoSelectChange: (value: boolean) => void;
  onDiscover: () => void;
  onToggle: (id: string) => void;
  onSelectAll: () => void;
  onSelectNone: () => void;
  onClear: () => void;
  onAdd: (id: string) => void;
}) {
  const [tab, setTab] = useState<"all" | "selected">("all");
  const [draft, setDraft] = useState("");
  const visible = tab === "all" ? models : models.filter((id) => selected.has(id));
  const add = () => {
    const id = draft.trim();
    if (!id) return;
    onAdd(id);
    setDraft("");
  };

  return <>
    <span className={styles.rowLabel}>{t("模型")}</span>
    <div className={styles.rowBody}>
      <div className={styles.segs} role="tablist">
        <button
          type="button"
          role="tab"
          aria-selected={tab === "all"}
          className={`${styles.seg} ${tab === "all" ? styles.segOn : ""}`}
          onClick={() => setTab("all")}
        >
          {t("供应商列表")}
        </button>
        <button
          type="button"
          role="tab"
          aria-selected={tab === "selected"}
          className={`${styles.seg} ${tab === "selected" ? styles.segOn : ""}`}
          onClick={() => setTab("selected")}
        >
          {t("仅所选")}
        </button>
      </div>
      <div className={styles.mbulk}>
        {models.length > 0 && <span className={styles.mbulkHint}>{t("已选 {count} / {total}", { count: selected.size, total: models.length })}</span>}
        <button type="button" className={styles.textAction} disabled={!models.length} onClick={onSelectAll}>{t("全选")}</button>
        <button type="button" className={styles.textAction} disabled={!models.length} onClick={onSelectNone}>{t("全不选")}</button>
      </div>
      <div className={styles.mchips}>
        {visible.length
          ? visible.map((id) => {
              const on = selected.has(id);
              return <button
                key={id}
                type="button"
                className={`${styles.mchip} ${on ? styles.mchipOn : ""}`}
                aria-pressed={on}
                title={id}
                onClick={() => onToggle(id)}
              >
                <span className={styles.mchipCheck} aria-hidden="true">✓</span>
                <span className={styles.mchipName}>{id}</span>
              </button>;
            })
          : <span className={styles.chipEmpty}>
              {tab === "selected"
                ? t("还没有选中的模型。")
                : t("还没有模型列表。点击「获取模型」自动发现，或在下方直接添加模型 ID。")}
            </span>}
      </div>
      <div className={styles.mfoot}>
        <TextInput
          className={styles.addInput}
          value={draft}
          placeholder={t("添加模型 ID，例如 deepseek-chat")}
          spellCheck={false}
          onChange={(event) => setDraft(event.target.value)}
          onKeyDown={(event) => {
            if (event.key === "Enter") {
              event.preventDefault();
              add();
            }
          }}
        />
        <button type="button" className={styles.textAction} disabled={!draft.trim()} onClick={add}>{t("添加模型")}</button>
        <button type="button" className={styles.textAction} disabled={!canDiscover || discovering} onClick={onDiscover}>
          {discovering ? t("获取中…") : models.length ? t("重新获取模型") : t("获取模型")}
        </button>
        {models.length > 0 && <span className={styles.mfootHint}>{t("供应商列表 · {count} 个模型", { count: models.length })}</span>}
        <button type="button" className={styles.textQuiet} disabled={!models.length || discovering} onClick={onClear}>
          {t("清除")}
        </button>
      </div>
      <div className={styles.listCheck}>
        <Checkbox checked={autoSelect} label={t("拉取模型列表后自动选中全部模型")} onChange={onAutoSelectChange} />
      </div>
      {configured > 0 && <p className={styles.rowHint}>{t("当前已配置 {count} 个模型。", { count: configured })}</p>}
      <p className={styles.rowHint}>
        {t("虚线框为未选中，点击可加入；保存后会把选中的模型加入供应商模型库，共用当前 Key 与端点。")}
      </p>
    </div>
  </>;
}
