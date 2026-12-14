import { useCallback, useEffect, useRef, useState } from "react";
import { PageActions } from "../../shell/PageActions";
import { PageContent } from "../../shell/layout/PageContent";
import { api, type Model, type ProviderBalance, type ProviderSummaryQuery } from "../../shared/api";
import { useAppStore } from "../../shared/store/appStore";
import controls from "../../shared/ui/Controls.module.scss";
import { Card } from "../../shared/ui/Card";
import { Icon } from "../../shared/ui/Icon";
import { chevronDownIcon, refreshIcon } from "../../shared/ui/icons";
import { TooltipTrigger } from "../../shared/ui/TooltipTrigger";
import { isProviderModel, providerVendors, type ProviderVendor } from "../providers/providerCatalog";
import { ProviderIcon } from "../providers/ProviderIcon";
import { BalanceTrendChart, type BalanceTrendPoint } from "./BalanceTrendChart";
import styles from "./ProviderSummaryPage.module.scss";

interface ConfiguredVendor {
  vendor: ProviderVendor;
  models: Model[];
  representative: Model | null;
}

const CURRENCY_SIGNS: Record<string, string> = {
  CNY: "¥",
  USD: "$",
  EUR: "€",
  GBP: "£",
};

function configuredVendors(models: Model[]): ConfiguredVendor[] {
  return providerVendors.flatMap((vendor) => {
    const own = models.filter((model) => isProviderModel(vendor, model));
    if (own.length === 0) return [];
    const representative = own.find((model) => model.api_key.trim()) ?? own[0];
    return [{ vendor, models: own, representative }];
  });
}

function errorText(cause: unknown): string {
  return cause instanceof Error ? cause.message : String(cause);
}

export function ProviderSummaryPage() {
  const { providerModels } = useAppStore();
  const configured = configuredVendors(providerModels);
  const queries: ProviderSummaryQuery[] = configured.flatMap(({ vendor, representative }) =>
    representative ? [{ vendorId: vendor.id, modelHash: representative.model_hash }] : [],
  );
  const signature = queries.map((query) => `${query.vendorId}:${query.modelHash}`).join("|");
  const [balances, setBalances] = useState<Record<string, ProviderBalance>>({});
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [expanded, setExpanded] = useState<Set<string>>(() => new Set());
  const [now, setNow] = useState(Date.now());
  const requestSeq = useRef(0);

  const load = useCallback(async (items: ProviderSummaryQuery[], background = false) => {
    const seq = ++requestSeq.current;
    if (!background) {
      setLoading(true);
      setError(null);
    }
    try {
      const result = items.length > 0 ? await api.providerSummary(items) : [];
      if (seq !== requestSeq.current) return;
      const next: Record<string, ProviderBalance> = {};
      for (const item of result) next[item.vendorId] = item;
      setBalances(next);
      setError(null);
    } catch (cause) {
      if (seq === requestSeq.current && !background) setError(errorText(cause));
    } finally {
      if (seq === requestSeq.current) setLoading(false);
    }
  }, []);

  useEffect(() => {
    void load(queries);
  }, [signature, load]);

  useEffect(() => {
    const timer = window.setInterval(() => {
      if (document.visibilityState === "visible") void load(queries, true);
    }, 60_000);
    return () => window.clearInterval(timer);
  }, [signature, load]);

  useEffect(() => {
    const timer = window.setInterval(() => setNow(Date.now()), 30_000);
    return () => window.clearInterval(timer);
  }, []);

  const toggle = (vendorId: string) => {
    setExpanded((current) => {
      const next = new Set(current);
      if (next.has(vendorId)) next.delete(vendorId);
      else next.add(vendorId);
      return next;
    });
  };

  const content = <section className={styles.page}>
    {error && <div className={styles.error} role="alert">{error}</div>}
    {configured.length === 0
      ? <div className={styles.empty}>
          <strong>{t("还没有配置供应商")}</strong>
          <span>{t("在供应商页面添加 API Key 后会显示在这里。")}</span>
        </div>
      : <div className={styles.cards}>
          {configured.map(({ vendor, models }) => <ProviderCard
            key={vendor.id}
            vendor={vendor}
            models={models}
            balance={balances[vendor.id]}
            loading={loading}
            expanded={expanded.has(vendor.id)}
            onToggle={() => toggle(vendor.id)}
            now={now}
          />)}
        </div>}
  </section>;

  return <>
    {configured.length > 0 && <PageActions>
      <TooltipTrigger label={t("刷新")}>
        <button
          type="button"
          className={`${controls.iconButton} ${styles.toolbarIcon}`}
          aria-label={t("刷新")}
          disabled={loading}
          onClick={() => void load(queries)}
        >
          <Icon className={loading ? controls.spin : ""} icon={refreshIcon} size="1.1em" />
        </button>
      </TooltipTrigger>
    </PageActions>}
    <PageContent sections={[{ key: "provider-summary", estimatedHeight: 280, content }]} />
  </>;
}

function ProviderCard({ vendor, models, balance, loading, expanded, onToggle, now }: {
  vendor: ProviderVendor;
  models: Model[];
  balance: ProviderBalance | undefined;
  loading: boolean;
  expanded: boolean;
  onToggle: () => void;
  now: number;
}) {
  const entries = balance?.balances ?? [];
  const hasBalance = balance?.status === "ok" && entries.length > 0;
  const value = hasBalance
    ? formatBalances(entries)
    : !balance && loading
      ? "…"
      : "—";
  const footer = balanceFooter(balance, loading, now);
  const footerTitle = balance?.status === "error" ? balance.error ?? footer : footer;
  const primary = hasBalance ? entries[0] : null;

  return <Card className={`${styles.card} ${expanded ? styles.cardExpanded : ""}`}>
    <button
      type="button"
      className={styles.cardHeader}
      aria-expanded={expanded}
      onClick={onToggle}
    >
      <span className={styles.identity}>
        <span className={styles.iconWell}>
          <ProviderIcon icon={vendor.icon} size={24} />
        </span>
        <span className={styles.identityText}>
          <span className={styles.name}>{vendor.name}</span>
          {!expanded && <span className={styles.modelCount}>
            {t("{count} 个模型", { count: models.length })}
          </span>}
        </span>
      </span>
      <Icon
        className={`${styles.chevron} ${expanded ? styles.chevronOpen : ""}`}
        icon={chevronDownIcon}
        size="1.1em"
      />
    </button>
    <div className={styles.balanceRow}>
      <span className={styles.balanceLabel}>{t("余额")}</span>
      <span
        className={styles.balanceValue}
        data-muted={!hasBalance ? true : undefined}
        data-error={balance?.status === "error" ? true : undefined}
      >{value}</span>
    </div>
    {expanded && primary && balance && <div className={styles.expandedContent}>
      <span className={styles.updatedText}>{updatedLabel(now, balance.updatedAtMs)}</span>
      <BalanceTrendChart
        points={trendPoints(balance, primary, now)}
        legendLabel={`${t("余额")} ${formatBalance(primary)}`}
      />
    </div>}
    {(!expanded || !hasBalance) && <div
      className={styles.footer}
      data-status={balance?.status ?? (loading ? "loading" : "idle")}
      title={footerTitle}
    >
      <span className={styles.footerDot} aria-hidden="true" />
      <span className={styles.footerText}>{footer}</span>
    </div>}
  </Card>;
}

function balanceFooter(balance: ProviderBalance | undefined, loading: boolean, now: number): string {
  if (!balance) return loading ? t("正在读取余额…") : t("暂无余额数据");
  if (balance.status === "unsupported") return t("暂不支持余额查询");
  if (balance.status === "missing_key") return t("未配置 API Key");
  if (balance.status === "error") return t("获取余额失败：{error}", { error: balance.error ?? "" });
  if (balance.balances.length === 0) return t("暂无余额数据");
  return updatedLabel(now, balance.updatedAtMs);
}

function updatedLabel(now: number, updatedAtMs: number): string {
  const diff = Math.max(0, now - updatedAtMs);
  if (diff < 60_000) return t("刚刚更新");
  if (diff < 3_600_000) return t("更新于 {count} 分钟前", { count: Math.floor(diff / 60_000) });
  if (diff < 86_400_000) return t("更新于 {count} 小时前", { count: Math.floor(diff / 3_600_000) });
  return t("更新于 {time}", { time: new Date(updatedAtMs).toLocaleString() });
}

function trendPoints(
  balance: ProviderBalance,
  primary: ProviderBalance["balances"][number],
  now: number,
): BalanceTrendPoint[] {
  const points: BalanceTrendPoint[] = balance.history
    .filter((point) => point.currency === primary.currency)
    .map((point) => ({ amount: point.amount, recordedAtMs: point.recordedAtMs }))
    .sort((left, right) => left.recordedAtMs - right.recordedAtMs);
  if (points.length === 0) {
    points.push({ amount: primary.amount, recordedAtMs: balance.updatedAtMs });
  }
  const last = points[points.length - 1];
  const endMs = Math.max(now, last.recordedAtMs + 1);
  points.push({ amount: primary.amount, recordedAtMs: endMs });
  return points;
}

function formatBalance({ currency, amount }: ProviderBalance["balances"][number]): string {
  const sign = CURRENCY_SIGNS[currency];
  const value = Math.abs(amount).toFixed(2);
  return sign ? `${amount < 0 ? "-" : ""}${sign}${value}` : `${amount.toFixed(2)} ${currency}`;
}

function formatBalances(entries: ProviderBalance["balances"]): string {
  return entries.map(formatBalance).join(" · ");
}
