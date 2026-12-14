import { isMaskIcon, vendorIconUrl } from "./providerCatalog";
import styles from "./ProviderIcon.module.scss";

export function ProviderIcon({ icon, size = 18 }: { icon: string; size?: number }) {
  const url = vendorIconUrl(icon);
  const style = { width: size, height: size };
  if (!url) {
    return <span className={styles.iconFallback} style={style} aria-hidden="true">
      {icon.slice(0, 1).toUpperCase()}
    </span>;
  }
  if (isMaskIcon(icon)) {
    return <span
      className={`${styles.icon} ${styles.maskIcon}`}
      style={{ ...style, maskImage: `url("${url}")`, WebkitMaskImage: `url("${url}")` }}
      aria-hidden="true"
    />;
  }
  return <img className={styles.icon} style={style} src={url} alt="" draggable={false} />;
}
