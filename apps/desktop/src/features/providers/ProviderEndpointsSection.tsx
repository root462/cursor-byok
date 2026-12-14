import { Icon } from "../../shared/ui/Icon";
import { checkIcon } from "../../shared/ui/icons";
import {
  protocolEndpoint,
  type ProviderPlan,
  type ProviderProtocol,
} from "./providerCatalog";
import styles from "./ProviderEditor.module.scss";

const PROTOCOL_LABELS: Record<ProviderProtocol, string> = {
  anthropic: "Anthropic",
  "openai-responses": "Responses",
  "openai-chat": "OpenAI",
};

export type ProbeResult =
  | { state: "testing" }
  | { state: "ok"; latencyMs: number }
  | { state: "failed"; error: string };

export function ProviderEndpointsSection({
  plan,
  protocols,
  selectedProtocol,
  probes,
  testing,
  canTest,
  onTest,
}: {
  plan: ProviderPlan | null;
  protocols: ProviderProtocol[];
  selectedProtocol: ProviderProtocol | null;
  probes: Partial<Record<ProviderProtocol, ProbeResult>>;
  testing: boolean;
  canTest: boolean;
  onTest: () => void;
}) {
  const selectedLabel = selectedProtocol ? PROTOCOL_LABELS[selectedProtocol] : "—";
  return <>
    <span className={styles.rowLabel}>{t("端点")}</span>
    <div className={styles.rowBody}>
      {protocols.length
        ? <div className={styles.eps}>
            {protocols.map((protocol) => {
              const url = plan ? protocolEndpoint(plan, protocol)?.baseUrl : null;
              const active = selectedProtocol === protocol;
              const probe = probes[protocol];
              return <div
                key={protocol}
                className={`${styles.ep} ${active ? styles.epOn : ""}`}
              >
                <span className={styles.epMark} aria-hidden="true" />
                <span className={styles.epLabel}>{PROTOCOL_LABELS[protocol]}</span>
                <code className={styles.epUrl} title={url ?? ""}>{url ?? "—"}</code>
                {probe?.state === "ok" && <span className={`${styles.res} ${styles.resOk}`}>
                  <Icon icon={checkIcon} size="0.75em" />
                  {t("{ms} 毫秒", { ms: probe.latencyMs })}
                </span>}
                {probe?.state === "testing" && <span className={`${styles.res} ${styles.resWait}`}>
                  {t("测试中…")}
                </span>}
                {probe?.state === "failed" && <span className={`${styles.res} ${styles.resBad}`} title={probe.error}>
                  {t("失败")}
                </span>}
              </div>;
            })}
          </div>
        : <p className={styles.rowHint}>{t("填写资源地址后显示端点。")}</p>}
      <div className={styles.epsActions}>
        <button type="button" className={styles.textAction} disabled={!canTest || testing} onClick={onTest}>
          {testing ? t("测试中…") : t("测试")}
        </button>
        {protocols.length > 0 && <span className={styles.rowHint}>{t("自动选择协议：{protocol}", { protocol: selectedLabel })}</span>}
      </div>
      <p className={styles.rowHint}>{t("端点由软件自动选择，无需手动设置。测试会同时请求每个协议对应的模型列表端点，延迟显示在对应协议上。")}</p>
    </div>
  </>;
}
