import { SecretTextInput, TextInput } from "../../shared/ui/FormControls";
import { Icon } from "../../shared/ui/Icon";
import { Select } from "../../shared/ui/Select";
import { checkIcon, editIcon, trashIcon } from "../../shared/ui/icons";
import type { ProviderPlan } from "./providerCatalog";
import styles from "./ProviderEditor.module.scss";

function maskKey(key: string): string {
  const trimmed = key.trim();
  if (trimmed.length <= 8) return "••••••••";
  return `${trimmed.slice(0, 3)}••••${trimmed.slice(-4)}`;
}

export function ProviderAccountSection({
  plans,
  planId,
  onPlanChange,
  requiresEndpoint,
  azureEndpoint,
  onAzureEndpointChange,
  apiKey,
  keyEditing,
  onKeyEditingChange,
  onApiKeyChange,
  onDeleteKey,
}: {
  plans: ProviderPlan[];
  planId: string;
  onPlanChange: (value: string) => void;
  requiresEndpoint: boolean;
  azureEndpoint: string;
  onAzureEndpointChange: (value: string) => void;
  apiKey: string;
  keyEditing: boolean;
  onKeyEditingChange: (value: boolean) => void;
  onApiKeyChange: (value: string) => void;
  onDeleteKey: () => void;
}) {
  const showInput = keyEditing || !apiKey.trim();
  return <>
    {plans.length > 1 && <>
      <span className={styles.rowLabel}>{t("套餐 / 区域")}</span>
      <div className={styles.rowBody}>
        <Select
          value={planId}
          ariaLabel={t("套餐 / 区域")}
          options={plans.map((plan) => ({ value: plan.id, label: plan.name }))}
          onChange={onPlanChange}
        />
      </div>
    </>}
    {requiresEndpoint && <>
      <span className={styles.rowLabel}>{t("资源地址")}</span>
      <div className={styles.rowBody}>
        <TextInput
          value={azureEndpoint}
          placeholder="https://example.openai.azure.com"
          autoComplete="off"
          spellCheck={false}
          onChange={(event) => onAzureEndpointChange(event.target.value)}
        />
        <p className={styles.rowHint}>{t("Azure 门户中该资源的终结点，例如 https://example.openai.azure.com")}</p>
      </div>
    </>}
    <span className={styles.rowLabel}>{t("账号")}</span>
    <div className={styles.rowBody}>
      <div className={styles.accts}>
        {showInput
          ? <div className={styles.accAdding}>
              <div className={styles.keyWrap}>
                <SecretTextInput
                  className={styles.addInput}
                  value={apiKey}
                  placeholder={t("粘贴 API Key")}
                  autoComplete="off"
                  spellCheck={false}
                  onChange={(event) => onApiKeyChange(event.target.value)}
                />
              </div>
              <div className={styles.keyBar}>
                <span className={styles.rowHint}>{t("每个模型配置只保存一个 Key，选中的模型共用这个 Key。")}</span>
                <span className={styles.grow} />
                {apiKey.trim() && <button type="button" className={styles.textQuiet} onClick={() => onKeyEditingChange(false)}>{t("完成")}</button>}
              </div>
            </div>
          : <div className={`${styles.acc} ${styles.accInUse}`}>
              <span className={styles.dot} aria-hidden="true"><Icon icon={checkIcon} size="0.6em" /></span>
              <span className={styles.accName}>{maskKey(apiKey)}</span>
              <button
                type="button"
                className={styles.keyEdit}
                title={t("编辑 API Key")}
                aria-label={t("编辑 API Key")}
                onClick={() => onKeyEditingChange(true)}
              >
                <Icon icon={editIcon} size="0.85em" />
              </button>
              <button
                type="button"
                className={`${styles.keyEdit} ${styles.keyDelete}`}
                title={t("删除 API Key")}
                aria-label={t("删除 API Key")}
                onClick={onDeleteKey}
              >
                <Icon icon={trashIcon} size="0.85em" />
              </button>
              <span className={styles.using}>{t("使用中")}</span>
            </div>}
      </div>
    </div>
  </>;
}
