"""Adds clinic_cases.csv: a monthly time series for the statsmodels notes."""
import numpy as np, pandas as pd

rng = np.random.default_rng(11)
months = pd.date_range("2019-01-01", "2025-12-01", freq="MS")   # 84 months
t = np.arange(len(months))

trend = 120 + 0.9 * t                                   # slow rise
season = 35 * np.sin(2 * np.pi * (months.month.to_numpy() - 3) / 12)   # peak after the long rains
noise = rng.normal(0, 12, len(months))
cases = (trend + season + noise).round().astype(int).clip(10)

tests = (cases * rng.uniform(3.0, 5.0, len(months))).round().astype(int)
ts = pd.DataFrame({"month": months.strftime("%Y-%m-%d"), "cases": cases, "tests_done": tests})
ts.to_csv("clinic_cases.csv", index=False)
print(ts.head(3).to_string(index=False)); print("rows:", len(ts))
