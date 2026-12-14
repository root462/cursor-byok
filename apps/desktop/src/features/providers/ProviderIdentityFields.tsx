import { TextInput } from "../../shared/ui/FormControls";
import styles from "./ProviderEditor.module.scss";

export function ProviderIdentityFields({ name, id, onNameChange }: {
  name: string;
  id: string;
  onNameChange: (value: string) => void;
}) {
  const group = name.trim() || id;
  return <>
    <span className={styles.rowLabel}>{t("名称")}</span>
    <div className={styles.rowBody}>
      <TextInput value={name} spellCheck={false} onChange={(event) => onNameChange(event.target.value)} />
    </div>
    <span className={styles.rowLabel}>ID</span>
    <div className={styles.rowBody}>
      <TextInput value={id} readOnly />
      <p className={styles.rowHint}>{t("模型会按「{group}」分组加入供应商模型库，供各客户端选用。", { group })}</p>
    </div>
  </>;
}
