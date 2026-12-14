import { useState } from "react";
import { PageContent } from "../../shell/layout/PageContent";
import { useAppStore } from "../../shared/store/appStore";
import { useMessage } from "../../shared/ui/message";
import { providerVendors, providerModelCount, type ProviderVendor } from "./providerCatalog";
import { ProviderAddDialog } from "./ProviderAddDialog";
import { ProviderIcon } from "./ProviderIcon";
import styles from "./ProvidersPage.module.scss";

export function ProvidersPage() {
  const { providerModels } = useAppStore();
  const message = useMessage();
  const [selected, setSelected] = useState<ProviderVendor | null>(null);

  const open = (vendor: ProviderVendor) => {
    if (vendor.unsupported) {
      message(t("cursor-byok 暂不支持添加该供应商"), { duration: 5_000 });
      return;
    }
    setSelected(vendor);
  };

  const content = <section className={styles.page}>
    <header className={styles.header}>
      <h1 className={styles.title}>{t("供应商")}</h1>
      <p className={styles.subtitle}>{t("维护供应商模型库，供各客户端选用")}</p>
    </header>
    <div className={styles.grid}>
      {providerVendors.map((vendor) => {
        const count = providerModelCount(vendor, providerModels);
        return <button
          key={vendor.id}
          type="button"
          className={styles.tile}
          title={count > 0 ? t("已配置 {count} 个模型", { count }) : vendor.name}
          onClick={() => open(vendor)}
        >
          <ProviderIcon icon={vendor.icon} />
          <span className={styles.name}>{vendor.name}</span>
          {count > 0 && <span className={styles.dot} aria-label={t("已配置 {count} 个模型", { count })} />}
        </button>;
      })}
    </div>
  </section>;

  return <>
    <PageContent sections={[{ key: "providers", estimatedHeight: 560, content }]} />
    {selected && <ProviderAddDialog
      key={selected.id}
      vendor={selected}
      models={providerModels}
      onClose={() => setSelected(null)}
    />}
  </>;
}
