//! Persists provider balance snapshots for the summary trend chart.
use sqlx::Row;

use crate::Result;

use super::Store;

const SNAPSHOT_MIN_INTERVAL_MS: i64 = 60_000;

#[derive(Debug, Clone)]
pub struct ProviderBalanceSnapshot {
    pub vendor_id: String,
    pub currency: String,
    pub amount: f64,
    pub recorded_at_ms: i64,
}

impl Store {
    /// Stores snapshots, skipping unchanged values recorded within the same minute.
    pub async fn record_provider_balance_snapshots(
        &self,
        snapshots: &[ProviderBalanceSnapshot],
    ) -> Result<()> {
        if snapshots.is_empty() {
            return Ok(());
        }
        let _write = self.writes.lock().await;
        let mut transaction = self.pool.begin().await?;
        for snapshot in snapshots {
            let last = sqlx::query(
                "SELECT amount, recorded_at_ms FROM provider_balance_history
                 WHERE vendor_id = ? AND currency = ?
                 ORDER BY recorded_at_ms DESC, id DESC LIMIT 1",
            )
            .bind(&snapshot.vendor_id)
            .bind(&snapshot.currency)
            .fetch_optional(&mut *transaction)
            .await?;
            if let Some(row) = last {
                let amount: f64 = row.try_get("amount")?;
                let recorded_at_ms: i64 = row.try_get("recorded_at_ms")?;
                let unchanged = (amount - snapshot.amount).abs() < 1e-9;
                let recent =
                    snapshot.recorded_at_ms.saturating_sub(recorded_at_ms) < SNAPSHOT_MIN_INTERVAL_MS;
                if unchanged && recent {
                    continue;
                }
            }
            sqlx::query(
                "INSERT INTO provider_balance_history(
                    vendor_id, currency, amount, recorded_at_ms
                 ) VALUES (?, ?, ?, ?)",
            )
            .bind(&snapshot.vendor_id)
            .bind(&snapshot.currency)
            .bind(snapshot.amount)
            .bind(snapshot.recorded_at_ms)
            .execute(&mut *transaction)
            .await?;
        }
        transaction.commit().await?;
        Ok(())
    }

    pub async fn provider_balance_history(
        &self,
        vendor_ids: &[String],
        since_ms: i64,
    ) -> Result<Vec<ProviderBalanceSnapshot>> {
        if vendor_ids.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["?"; vendor_ids.len()].join(", ");
        let query = format!(
            "SELECT vendor_id, currency, amount, recorded_at_ms
             FROM provider_balance_history
             WHERE recorded_at_ms >= ? AND vendor_id IN ({placeholders})
             ORDER BY recorded_at_ms, id"
        );
        let mut query = sqlx::query(&query).bind(since_ms);
        for vendor_id in vendor_ids {
            query = query.bind(vendor_id);
        }
        let rows = query.fetch_all(&self.pool).await?;
        rows.into_iter()
            .map(|row| {
                Ok(ProviderBalanceSnapshot {
                    vendor_id: row.try_get("vendor_id")?,
                    currency: row.try_get("currency")?,
                    amount: row.try_get("amount")?,
                    recorded_at_ms: row.try_get("recorded_at_ms")?,
                })
            })
            .collect()
    }
}
