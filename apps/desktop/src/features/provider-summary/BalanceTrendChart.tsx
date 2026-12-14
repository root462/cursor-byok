import { useEffect, useMemo, useRef, useState } from "react";
import styles from "./ProviderSummaryPage.module.scss";

export interface BalanceTrendPoint {
  amount: number;
  recordedAtMs: number;
}

const CHART_HEIGHT = 188;
const PAD_TOP = 14;
const PAD_BOTTOM = 14;

function clockLabel(ms: number): string {
  const date = new Date(ms);
  return `${String(date.getHours()).padStart(2, "0")}:${String(date.getMinutes()).padStart(2, "0")}`;
}

export function BalanceTrendChart({ points, legendLabel }: {
  points: BalanceTrendPoint[];
  legendLabel: string;
}) {
  const frameRef = useRef<HTMLDivElement>(null);
  const [width, setWidth] = useState(0);

  useEffect(() => {
    const element = frameRef.current;
    if (!element) return;
    const update = () => setWidth(element.clientWidth);
    update();
    const observer = new ResizeObserver(update);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  const geometry = useMemo(() => {
    if (points.length === 0 || width <= 0) return null;
    const first = points[0];
    const last = points[points.length - 1];
    const values = points.map((point) => point.amount);
    let min = Math.min(...values);
    let max = Math.max(...values);
    const span = max - min;
    const padding = Math.max(span * 0.2, Math.max(Math.abs(max) * 0.02, 0.02));
    min -= padding;
    max += padding;
    const timeSpan = Math.max(last.recordedAtMs - first.recordedAtMs, 1);
    const plotHeight = CHART_HEIGHT - PAD_TOP - PAD_BOTTOM;
    const coordinates = points.map((point) => ({
      x: ((point.recordedAtMs - first.recordedAtMs) / timeSpan) * width,
      y: PAD_TOP + (1 - (point.amount - min) / (max - min)) * plotHeight,
    }));
    const linePath = coordinates
      .map((point, index) => `${index === 0 ? "M" : "L"}${point.x.toFixed(2)} ${point.y.toFixed(2)}`)
      .join(" ");
    const end = coordinates[coordinates.length - 1];
    const start = coordinates[0];
    const areaPath = `${linePath} L${end.x.toFixed(2)} ${CHART_HEIGHT} L${start.x.toFixed(2)} ${CHART_HEIGHT} Z`;
    return { linePath, areaPath, firstMs: first.recordedAtMs };
  }, [points, width]);

  const gridLines = [0, 1, 2, 3].map(
    (index) => PAD_TOP + ((CHART_HEIGHT - PAD_TOP - PAD_BOTTOM) * index) / 3,
  );

  return <div className={styles.trend}>
    <span className={styles.trendTitle}>{t("余额走势")}</span>
    <div ref={frameRef} className={styles.chartFrame}>
      {geometry && <svg
        width={width}
        height={CHART_HEIGHT}
        viewBox={`0 0 ${width} ${CHART_HEIGHT}`}
        role="img"
        aria-label={t("余额走势")}
      >
        {gridLines.map((y, index) => <line
          key={index}
          x1={0}
          x2={width}
          y1={y}
          y2={y}
          className={styles.chartGrid}
        />)}
        <path d={geometry.areaPath} fill="#3b82f6" fillOpacity={0.08} />
        <path d={geometry.linePath} className={styles.chartLine} fill="none" />
      </svg>}
    </div>
    <div className={styles.chartAxis}>
      <span>{geometry ? clockLabel(geometry.firstMs) : "--:--"}</span>
      <span>{t("现在")}</span>
    </div>
    <div className={styles.trendLegend}>
      <span className={styles.legendDot} aria-hidden="true" />
      <span>{legendLabel}</span>
    </div>
  </div>;
}
