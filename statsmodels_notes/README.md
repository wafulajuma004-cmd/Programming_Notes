# Statsmodels notes: statistical analysis in Python

Wafula Juma · December 2026

> These notes follow on from the data science notes in this repository and use the same practice datasets. The worked notebook, `10_statsmodels.ipynb`, every dataset it needs and `make_clinic_cases.py` (which builds the time series data) are all in this folder, so the notebook runs with no setup beyond `pip install statsmodels`.

## Introduction

**Statsmodels** is the Python library for *statistical inference*: it fits a model and then tells you how much to believe it, with coefficients, standard errors, p-values, confidence intervals and diagnostic tests laid out in a summary table. It is the tool you reach for when the question is “is this effect real, and how big is it?” rather than “what will happen next?”

These notes work through it from a first regression to mixed models and time series forecasting, with every step explained. They follow on from the **Data science notes**, and use the same practice datasets.

### Statsmodels or scikit-learn?

Both fit regressions. They answer different questions, and most projects use both.

|  | statsmodels | scikit-learn |
| --- | --- | --- |
| Built for | explaining: how and why | predicting: what next |
| Gives you | coefficients with p-values, confidence intervals, diagnostics | predictions and accuracy scores |
| Default output | a full summary table | the fitted object, nothing printed |
| Model written as | `"y ~ x1 + x2"`, an R-style formula | `X` and `y` arrays |
| Intercept | you add it (or the formula does) | added automatically |
| Strong at | GLMs, mixed models, ANOVA, time series, hypothesis tests | pipelines, cross-validation, many algorithms, large data |
| Weak at | cross-validation, very large datasets | anything needing a p-value |

A simple rule: if a reader will ask “is that difference significant?”, use statsmodels. If they will ask “how accurate is it on new samples?”, use scikit-learn.

### Installation

```bash
pip install statsmodels
```

Or with conda: `conda install statsmodels`. It comes with Anaconda already, and is preinstalled in Google Colab. It needs NumPy, pandas, SciPy and patsy, which pip installs for you.

```python
import statsmodels.api as sm
print(sm.__version__)        # 0.15.0 when these notes were written
```

For the charts in these notes you also want Matplotlib and Seaborn:

```bash
pip install numpy pandas scipy matplotlib seaborn statsmodels
```

### The two ways in

Statsmodels has two front doors, and new users find this confusing. Both are used throughout:

```python
import statsmodels.api as sm          # the array interface, and everything else
import statsmodels.formula.api as smf # the formula interface: smf.ols("y ~ x", data=df)
```

Section 1 explains when to use which.

### The datasets

Four of these come from the Data science notes; run its `make_datasets.py` once to create them. The fifth is new and the script is below.

| File | Holds | Used for |
| --- | --- | --- |
| `expression.csv` | 20 genes measured in 120 tumour and normal samples, with age, sex and batch | regression, ANOVA, logistic regression, multiple testing |
| `proteins.csv` | 300 proteins: organism, length, weight, isoelectric point, hydrophobicity, location, melting temperature | linear regression, diagnostics, robust and quantile regression |
| `variants.db` | SQLite: 40 samples from 20 patients, 8 genes, 400 genetic variants | count models, mixed effects models |
| `cells.csv` | 300 immune cells, 8 marker genes | extra practice |
| `clinic_cases.csv` | **new**: 84 months of clinic case counts, 2019 to 2025 | time series |

### The script for the new dataset

Save this as `make_clinic_cases.py` and run it once. It builds a monthly series with three ingredients that every real time series has: a slow upward **trend**, a repeating yearly **season**, and random **noise**.

```python
"""make_clinic_cases.py - a monthly time series for the statsmodels notes."""
import numpy as np
import pandas as pd

rng = np.random.default_rng(11)
months = pd.date_range("2019-01-01", "2025-12-01", freq="MS")   # 84 months
t = np.arange(len(months))

trend = 120 + 0.9 * t                                           # a slow rise
season = 35 * np.sin(2 * np.pi * (months.month.to_numpy() - 3) / 12)   # a yearly cycle
noise = rng.normal(0, 12, len(months))

cases = (trend + season + noise).round().astype(int).clip(10)
tests = (cases * rng.uniform(3.0, 5.0, len(months))).round().astype(int)

pd.DataFrame({"month": months.strftime("%Y-%m-%d"),
              "cases": cases,
              "tests_done": tests}).to_csv("clinic_cases.csv", index=False)
print("saved clinic_cases.csv")
```

The data is simulated, so we know the true answers: cases rise by about 0.9 a month and peak in the middle of each year. Section 13 tries to recover both from the numbers alone.

### The notebook

`10_statsmodels.ipynb` holds this whole document as runnable cells, each with its explanation above it. Start Jupyter in the folder with the data files:

```bash
pip install notebook nbclassic
jupyter nbclassic
```

### How to read these notes

- Outputs are shown as `# comments` or as tables, taken from an actual run.
- Where a number is quoted in the text, it came from that run; yours will match, because the datasets use a fixed random seed.
- Statsmodels prints wide summary tables. Where only part of one matters, these notes show that part.

## 1. Two ways to write a model

Statsmodels accepts the same model in two forms. Learn the formula form first: it is shorter, it handles categories by itself, and it reads like the model you would write on paper.

### 1.1 Setup

```python
import numpy as np
import pandas as pd
import statsmodels.api as sm
import statsmodels.formula.api as smf

p = pd.read_csv("proteins.csv")
p.head(3)
```

### 1.2 The formula API

Write the model as text: the thing being explained, a tilde, then the things explaining it.

```python
model = smf.ols("melting_temp_c ~ gravy + length_aa", data=p).fit()
model.params
# Intercept    51.7411
# gravy         4.2120
# length_aa    -0.0042
```

Three things happened without being asked: the intercept was added, the column names were read from the DataFrame, and any row with a missing value was dropped.

### 1.3 The array API

The same model with arrays. Note `add_constant`: forget it and you fit a line forced through the origin, which is almost never what you want.

```python
X = sm.add_constant(p[["gravy", "length_aa"]])   # adds a column of 1s for the intercept
y = p["melting_temp_c"]

model2 = sm.OLS(y, X).fit()
np.allclose(model.params.values, model2.params.values)    # True: identical
```

Use the array form when the data is already a NumPy array, when the columns are generated in code, or when you are feeding statsmodels from a scikit-learn pipeline.

### 1.4 What a formula can say

| Formula | Means |
| --- | --- |
| `y ~ x` | a straight line |
| `y ~ x1 + x2` | two predictors, each with its own slope |
| `y ~ C(organism)` | treat organism as a category: one coefficient per level |
| `y ~ x1 * x2` | both, plus their interaction |
| `y ~ x1 : x2` | the interaction only |
| `y ~ np.log(x)` | transform the column inside the formula |
| `y ~ x + I(x**2)` | a curve; `I()` means “treat this arithmetically” |
| `y ~ C(organism) - 1` | drop the intercept, giving one mean per group |
| `y ~ .` | not supported; list the columns |

```python
smf.ols("melting_temp_c ~ np.log(length_aa)", data=p).fit().params
# Intercept            59.980
# np.log(length_aa)    -1.847

smf.ols("melting_temp_c ~ C(organism) - 1", data=p).fit().params.round(2)
# C(organism)[E. coli]           46.57
# C(organism)[Human]             46.61
# C(organism)[Mouse]             47.75
# C(organism)[T. thermophilus]   61.73
```

That last one is a neat trick: with the intercept removed, each coefficient is simply that group’s mean.

### 1.5 What a fitted model holds

`.fit()` returns a results object. The summary table is the printed view; everything in it is also available as a number you can use.

```python
model.params            # the coefficients
model.bse               # their standard errors
model.pvalues           # the p-values
model.conf_int()        # 95% confidence intervals
model.rsquared          # 0.1782
model.rsquared_adj
model.aic, model.bic    # for comparing models
model.fittedvalues      # the predictions for the data it was fitted on
model.resid             # the errors: actual minus fitted
model.nobs              # 300
model.df_resid          # 297 degrees of freedom left
model.predict(new_data) # predictions for new rows
model.summary()         # the whole table
```

Because `params` and `pvalues` are pandas Series, you can build your own result tables from them:

```python
pd.DataFrame({"coef": model.params.round(3),
              "p": model.pvalues.round(4),
              "lo": model.conf_int()[0].round(3),
              "hi": model.conf_int()[1].round(3)})
```

### 1.6 The model families

Every one of these takes a formula and returns a results object with a summary, so once you can read one, you can read them all.

| Function | Use for | Section |
| --- | --- | --- |
| `smf.ols` | a numeric outcome | 3, 4 |
| `smf.logit` | a yes/no outcome | 7 |
| `smf.glm` | counts, proportions, other distributions | 8 |
| `smf.mixedlm` | repeated measures, grouped data | 9 |
| `smf.rlm` | a numeric outcome with outliers | 10 |
| `smf.quantreg` | the median, or any other quantile | 10 |
| `smf.poisson`, `smf.negativebinomial` | counts (shortcuts for `glm`) | 8 |
| `sm.tsa.SARIMAX`, `sm.tsa.seasonal_decompose` | time series | 13 |

## 2. Descriptive statistics and simple tests

Before any model, describe the data. Statsmodels adds confidence intervals and tests to what pandas already gives you.

### 2.1 DescrStatsW: a summary with a confidence interval

```python
d = sm.stats.DescrStatsW(p["melting_temp_c"])

d.mean                   # 48.511
d.std                    # 5.759
d.tconfint_mean()        # (47.855, 49.166)   the 95% CI for the mean
```

The W stands for *weighted*: pass `weights=` when some observations count for more, as with survey data.

### 2.2 Comparing two groups

```python
human = p.loc[p.organism == "Human", "melting_temp_c"]
ecoli = p.loc[p.organism == "E. coli", "melting_temp_c"]

sm.stats.ttest_ind(human, ecoli)
# (0.0806, 0.9359, 200.0)    t statistic, p-value, degrees of freedom
```

p is 0.94, so there is no evidence that human and *E. coli* proteins differ in melting temperature. That is correct: the dataset only made *T. thermophilus* different.

A p-value alone is thin. `CompareMeans` adds the interval, which shows *how* equal they are:

```python
cm = sm.stats.CompareMeans(sm.stats.DescrStatsW(human), sm.stats.DescrStatsW(ecoli))
cm.tconfint_diff(usevar="unequal")       # (-0.833, 0.911)
```

The difference is somewhere between −0.8 and +0.9 °C. That is not merely “not significant”: it is precisely estimated and small. Reporting the interval says far more than reporting p = 0.94.

### 2.3 Proportions

```python
from statsmodels.stats.proportion import proportions_ztest, proportion_confint

# 34 of 60 tumour samples and 21 of 60 normal samples are from women
count = np.array([34, 21])
nobs = np.array([60, 60])

proportions_ztest(count, nobs)      # (2.382, 0.0172)
proportion_confint(34, 60, method="wilson")    # (0.441, 0.684)
```

Use `method="wilson"` for the interval: the textbook formula misbehaves when the proportion is near 0 or 1, or the sample is small.

### 2.4 Contingency tables

`sm.stats.Table` wraps a cross-tabulation and tests whether the two variables are related.

```python
df = pd.read_csv("expression.csv").drop_duplicates()
table = sm.stats.Table(pd.crosstab(df["batch"], df["condition"]))

table.test_nominal_association()
# statistic 1.378   df 2   pvalue 0.502
```

p = 0.50, so the batches are balanced across tumour and normal: the experiment was laid out properly. Had they been unbalanced, any gene difference would be partly a processing artefact and impossible to untangle.

The Pearson residuals show *where* a table departs from independence. Anything beyond about ±2 is worth a look.

```python
table.resid_pearson.round(2)
# condition  Normal  Tumour
# batch
# A           -0.65    0.65
# B            0.46   -0.46
# C            0.22   -0.22
```

All small, as expected.

### 2.5 Which test, and where it lives

| Question | Function |
| --- | --- |
| One mean against a value | `sm.stats.DescrStatsW(x).ttest_mean(value)` |
| Two independent means | `sm.stats.ttest_ind(a, b)` |
| Paired measurements | `scipy.stats.ttest_rel(a, b)` |
| Two proportions | `proportions_ztest(count, nobs)` |
| Two categorical variables | `sm.stats.Table(crosstab).test_nominal_association()` |
| Three or more means | ANOVA, section 6 |
| Not normally distributed | `scipy.stats.mannwhitneyu`, `kruskal` |

SciPy covers the classic tests; statsmodels adds the intervals, the effect sizes and the model-based versions.

## 3. Linear regression and the summary table

The summary table is the reason statsmodels exists. Learn to read this one and you can read every model in the library.

### 3.1 Fit a simple regression

Does hydrophobicity predict how heat-resistant a protein is? GRAVY is a hydrophobicity score: positive means water-avoiding.

```python
model = smf.ols("melting_temp_c ~ gravy", data=p).fit()
print(model.summary())
```

### 3.2 The output

```text
                            OLS Regression Results
==============================================================================
Dep. Variable:         melting_temp_c   R-squared:                       0.120
Model:                            OLS   Adj. R-squared:                  0.117
Method:                 Least Squares   F-statistic:                     40.69
Date:                Sat, 26 Dec 2026   Prob (F-statistic):           6.81e-10
Time:                        16:36:57   Log-Likelihood:                -931.71
No. Observations:                 300   AIC:                             1867.
Df Residuals:                     298   BIC:                             1875.
Df Model:                           1
Covariance Type:            nonrobust
==============================================================================
                 coef    std err          t      P>|t|      [0.025      0.975]
------------------------------------------------------------------------------
Intercept     49.1781      0.330    149.047      0.000      48.529      49.827
gravy          4.2988      0.674      6.379      0.000       2.973       5.625
==============================================================================
Omnibus:                       91.181   Durbin-Watson:                   2.051
Prob(Omnibus):                  0.000   Jarque-Bera (JB):              186.407
Skew:                           1.580   Prob(JB):                     3.33e-41
Kurtosis:                       5.219   Cond. No.                         2.22
==============================================================================
```

### 3.3 Reading the top block: how well does the model do?

| Entry | Here | Means |
| --- | --- | --- |
| **R-squared** | 0.120 | the model explains 12% of the variation in melting temperature; the other 88% is still unexplained |
| **Adj. R-squared** | 0.117 | R² with a penalty for each predictor added. Use this one to compare models |
| **F-statistic** and **Prob (F-statistic)** | 40.69, 6.8e-10 | does the model beat an empty model that just predicts the mean? Here, clearly yes |
| **No. Observations** | 300 | rows used. **Check this**: if it is lower than your dataset, rows were dropped for missing values |
| **Df Residuals** | 298 | observations minus parameters: how much information is left |
| **AIC**, **BIC** | 1867, 1875 | for comparing models on the same data. Lower is better |
| **Covariance Type** | nonrobust | how the standard errors were worked out (see 5.6) |

A low R² is not automatically a bad model. In biology, where outcomes have many causes, an R² of 0.12 from a single predictor can be a real and useful finding. In a physics calibration, 0.12 would mean something is broken.

### 3.4 Reading the middle block: the coefficients

This is the part that answers the question.

| Column | Means |
| --- | --- |
| **coef** | how much the outcome moves per one-unit rise in this predictor, with the others held fixed |
| **std err** | the uncertainty in that estimate |
| **t** | coef divided by std err: how many standard errors from zero |
| **P>\|t\|** | the p-value: the chance of a coefficient this large if the true one were zero |
| **\[0.025, 0.975\]** | the 95% confidence interval |

In words: **a protein one GRAVY unit more hydrophobic melts about 4.30 °C higher** (95% CI 2.97 to 5.63, p < 0.001). The intercept, 49.18 °C, is the predicted melting point at GRAVY = 0.

Read the interval, not just the p-value. “4.3 °C, between 3.0 and 5.6” is a finding. “p < 0.001” on its own says the effect is probably not zero and nothing about whether it matters.

### 3.5 Reading the bottom block: warnings

These test the model’s assumptions, covered properly in section 5.

| Entry | Checks | Here |
| --- | --- | --- |
| **Omnibus**, **Prob(Omnibus)** | are the residuals normal? | p < 0.001: no |
| **Jarque-Bera**, **Prob(JB)** | the same, a second way | agrees |
| **Skew** | lopsidedness of the residuals; 0 is symmetric | 1.58, a long right tail |
| **Kurtosis** | heaviness of the tails; 3 is normal | 5.22, heavy |
| **Durbin-Watson** | are consecutive residuals correlated? 2 is fine, below 1 or above 3 is a problem | 2.05, fine |
| **Cond. No.** | are the predictors tangled together? Over 30 is a warning | 2.22, fine |

The skew and kurtosis flags here come from the thermophile proteins, which form a second cluster 15 °C above everything else. The model does not know about them yet. Section 4 adds organism and the warnings disappear.

**That is the habit worth forming**: a warning in this block is a question about the data, not a technicality to ignore.

### 3.6 Getting the numbers out

For a report you usually want your own table rather than the whole printout.

```python
pd.DataFrame({
    "coefficient": model.params.round(3),
    "std_error": model.bse.round(3),
    "p_value": model.pvalues.round(5),
    "ci_low": model.conf_int()[0].round(3),
    "ci_high": model.conf_int()[1].round(3),
})
```

|  | coefficient | std\_error | p\_value | ci\_low | ci\_high |
| --- | --- | --- | --- | --- | --- |
| Intercept | 49.178 | 0.330 | 0.0 | 48.529 | 49.827 |
| gravy | 4.299 | 0.674 | 0.0 | 2.973 | 5.625 |

`model.summary2().tables[1]` gives the same thing as a DataFrame directly, and `model.summary().as_latex()` or `.as_csv()` export the whole table.

### 3.7 Predicting, with the right interval

There are two kinds of interval, and mixing them up is a common error.

- A **confidence interval** covers the *average* outcome for proteins with these properties.
- A **prediction interval** covers *one new protein*, and is much wider, because individuals vary around the average.

```python
model2 = smf.ols("melting_temp_c ~ gravy + length_aa", data=p).fit()
new = pd.DataFrame({"gravy": [0.0, 0.5], "length_aa": [300, 300]})

model2.get_prediction(new).summary_frame(alpha=0.05).round(2)
```

| mean | mean\_se | mean\_ci\_lower | mean\_ci\_upper | obs\_ci\_lower | obs\_ci\_upper |
| --- | --- | --- | --- | --- | --- |
| 50.47 | 0.43 | 49.63 | 51.31 | 40.11 | 60.83 |
| 52.58 | 0.59 | 51.41 | 53.74 | 42.19 | 62.97 |

The average 300-residue protein with GRAVY 0 melts between 49.6 and 51.3 °C. But any *particular* such protein could be anywhere from 40 to 61 °C. If someone asks “what will this protein do?”, the wide interval is the honest answer.

## 4. Multiple regression

One predictor is rarely the whole story. Multiple regression asks what each predictor contributes **once the others are accounted for**, which is a different and usually more useful question.

### 4.1 Adding predictors

```python
full = smf.ols(
    "melting_temp_c ~ gravy + length_aa + isoelectric_point + C(organism) + C(location)",
    data=p).fit()
print(full.summary().tables[1])
```

```text
==================================================================================================
                                     coef    std err          t      P>|t|      [0.025      0.975]
--------------------------------------------------------------------------------------------------
Intercept                         49.4945      0.762     64.913      0.000      47.994      50.995
C(organism)[T.Human]               0.2954      0.356      0.830      0.407      -0.405       0.996
C(organism)[T.Mouse]               0.8111      0.417      1.943      0.053      -0.010       1.633
C(organism)[T.T. thermophilus]    15.1382      0.511     29.607      0.000      14.132      16.145
C(location)[T.Membrane]            1.1511      0.438      2.630      0.009       0.290       2.013
C(location)[T.Nucleus]            -0.0540      0.356     -0.152      0.879      -0.755       0.646
C(location)[T.Secreted]            0.2528      0.439      0.576      0.565      -0.611       1.117
gravy                              3.5322      0.353      9.996      0.000       2.837       4.228
length_aa                         -0.0041      0.000     -9.519      0.000      -0.005      -0.003
isoelectric_point                 -0.0272      0.094     -0.289      0.773      -0.213       0.158
==================================================================================================
```

R² has jumped from 0.12 to **0.830**.

### 4.2 Reading categorical coefficients

`C(organism)` has four levels but only three coefficients. One level, *E. coli* here, becomes the **reference**, absorbed into the intercept; each other coefficient is the difference **from that reference**.

So, holding everything else equal:

- A *T. thermophilus* protein melts **15.14 °C higher** than an *E. coli* protein (CI 14.13 to 16.15).
- Human proteins are 0.30 °C higher, which is well inside the noise (p = 0.41).
- Membrane proteins melt 1.15 °C higher than cytoplasmic ones (p = 0.009).

Statsmodels picks the reference alphabetically. To choose it yourself:

```python
smf.ols("melting_temp_c ~ C(organism, Treatment(reference='Human'))", data=p).fit()
```

### 4.3 What “holding the others fixed” changes

Compare `gravy` across the two models:

| Model | gravy coefficient |
| --- | --- |
| Alone (section 3) | 4.30 |
| With organism, location, length, pI | 3.53 |

Part of what looked like a hydrophobicity effect was really an organism effect, because thermophile proteins are both more hydrophobic and more stable. The second number is the better estimate of hydrophobicity’s own contribution.

This is also the trap: adding or removing a predictor changes every other coefficient. Decide what belongs in the model from how the biology works, not by hunting for the combination that gives the smallest p-value.

### 4.4 Interactions

An interaction asks whether one predictor’s effect **depends on** another.

```python
# does hydrophobicity matter more in some locations than others?
smf.ols("melting_temp_c ~ gravy * C(location)", data=p).fit()
```

`gravy * C(location)` expands to `gravy + C(location) + gravy:C(location)`: both main effects plus the interaction. The interaction coefficients say how much the GRAVY slope differs in each location compared with the reference location.

If an interaction is significant, do not interpret the main effects on their own: the effect of GRAVY now depends on where the protein sits.

### 4.5 Comparing models properly

Two **nested** models (one is the other plus extra terms) can be compared with an F-test.

```python
import statsmodels.stats.anova as smanova

small = smf.ols("melting_temp_c ~ gravy + length_aa + isoelectric_point", data=p).fit()
smanova.anova_lm(small, full)
```

|  | df\_resid | ssr | df\_diff | ss\_diff | F | Pr(>F) |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 296 | 8118.23 |  |  |  |  |
| 1 | 290 | 1687.01 | 6.0 | 6431.22 | 184.26 | <0.0001 |

Adding organism and location was worth it: the unexplained variation (`ssr`) fell from 8118 to 1687, and F = 184 with p below 0.0001.

For models that are **not** nested, compare AIC or BIC instead; lower is better, and a gap under about 2 is not meaningful.

```python
for name, m in [("small", small), ("full", full)]:
    print(f"{name:6} AIC {m.aic:8.1f}   BIC {m.bic:8.1f}   adj R2 {m.rsquared_adj:.3f}")
# small  AIC   1848.8   BIC   1863.6   adj R2 0.176
# full   AIC   1389.4   BIC   1426.5   adj R2 0.825
```

### 4.6 Which predictors matter most?

Raw coefficients are in their own units, so 3.53 (per GRAVY unit) and −0.0041 (per amino acid) cannot be compared directly. **Standardise** the numeric predictors first and the coefficients become comparable: each is the change in °C per one standard deviation.

```python
z = p.copy()
for col in ["gravy", "length_aa", "isoelectric_point"]:
    z[col] = (z[col] - z[col].mean()) / z[col].std()

smf.ols("melting_temp_c ~ gravy + length_aa + isoelectric_point + C(organism) + C(location)",
        data=z).fit().params.round(2)
```

```text
gravy                1.64        per standard deviation
length_aa           -1.35
isoelectric_point   -0.04
```

Now they can be ranked: hydrophobicity (1.64 °C per sd) matters slightly more than length (−1.35), and the isoelectric point barely at all. The categorical coefficients are unchanged, since categories have no scale to standardise.

An alternative is the **ANOVA table** of the full model, which attributes variation to each term (section 6).

### 4.7 Three habits worth keeping

- **Check `No. Observations`.** Statsmodels drops any row with a missing value anywhere in the formula, silently. A model fitted on 240 of 300 rows is a different model.
- **Do not read a coefficient as a cause.** “Membrane proteins melt 1.15 °C higher” is an association in this dataset; only an experiment can show that moving a protein to a membrane *makes* it more stable.
- **More predictors always raise R².** That is why adjusted R², AIC and the F-test exist. With enough predictors you can fit anything, including the noise.

## 5. Checking the assumptions

A regression’s p-values are only trustworthy if four things hold. Statsmodels gives you a test for each, and the whole check takes a few lines.

| Assumption | Means | How to check |
| --- | --- | --- |
| **Linearity** | the relationship really is a straight line | residuals against fitted values: no curve |
| **Independence** | one observation’s error says nothing about the next | Durbin-Watson; study design |
| **Equal variance** (homoscedasticity) | the spread of errors is the same everywhere | Breusch-Pagan; the same residual plot |
| **Normal residuals** | the errors follow a bell curve | Q-Q plot; Jarque-Bera |

None is about the *predictors* being normal, a common misunderstanding. The assumptions are about the **residuals**.

### 5.1 The one plot that shows three problems at once

Residuals against fitted values. You want a shapeless band around zero.

```python
import matplotlib.pyplot as plt
import scipy.stats as st

fig, axes = plt.subplots(1, 3, figsize=(14, 4))

axes[0].scatter(full.fittedvalues, full.resid, alpha=0.5)
axes[0].axhline(0, ls="--", c="grey")
axes[0].set(title="Residuals vs fitted", xlabel="fitted °C", ylabel="residual")

st.probplot(full.resid, dist="norm", plot=axes[1])
axes[1].set_title("Q-Q plot of residuals")

axes[2].hist(full.resid, bins=30)
axes[2].set(title="Residuals", xlabel="°C")
plt.tight_layout(); plt.show()
```

What to look for:

- A **curve** in the first plot means the relationship is not linear: add a squared term or transform the outcome.
- A **funnel** that widens to the right means unequal variance: transform the outcome, or use robust standard errors (5.6).
- Points far from the line at the ends of the Q-Q plot mean heavy tails.

### 5.2 Equal variance: Breusch-Pagan

```python
from statsmodels.stats.diagnostic import het_breuschpagan

lm, lm_p, f, f_p = het_breuschpagan(full.resid, full.model.exog)
print(f"Breusch-Pagan p = {lm_p:.4f}")      # 0.9495
```

The null hypothesis is equal variance, so a **high** p-value is the good result. Here p = 0.95: no problem.

`het_white` is a more general version that also catches variance depending on combinations of predictors.

### 5.3 Normality of the residuals

```python
from statsmodels.stats.stattools import jarque_bera

jb_stat, jb_p, skew, kurtosis = jarque_bera(full.resid)
print(f"Jarque-Bera p = {jb_p:.4f}")        # 0.7209
```

Again a high p-value is good. Compare with section 3, where the single-predictor model failed this badly (p = 3e−41). Adding organism fixed it, because the thermophile cluster was the source of the skew. **A failed assumption is usually a missing predictor.**

With more than about 30 observations per group, mild non-normality matters little: the central limit theorem protects the coefficient tests.

### 5.4 Independence: Durbin-Watson

```python
from statsmodels.stats.stattools import durbin_watson

durbin_watson(full.resid)        # 2.221
```

Around 2 means no correlation between consecutive residuals; below 1 or above 3 is a problem. It matters most for data in time order (section 13) or data with a grouping structure, such as several samples from one patient (section 9).

### 5.5 Multicollinearity: the VIF

When two predictors carry nearly the same information, the model cannot tell their effects apart. The coefficients become unstable and their standard errors balloon, even though predictions stay fine.

The **variance inflation factor** measures it: how much wider a coefficient’s variance is because of the other predictors.

```python
from statsmodels.stats.outliers_influence import variance_inflation_factor

X = p[["gravy", "length_aa", "isoelectric_point", "mol_weight_kda"]].assign(const=1)
pd.Series([variance_inflation_factor(X.values, i) for i in range(X.shape[1])],
          index=X.columns).round(2)
```

```text
gravy                  1.00
length_aa            543.78
isoelectric_point      1.01
mol_weight_kda       543.71
const                  1.00
```

**543.** Molecular weight is just length times about 110 daltons, so the two columns are nearly the same number twice. Rules of thumb: under 5 is fine, over 10 is a problem.

The fix is to drop one of them, not to agonise over which:

```python
both = smf.ols("melting_temp_c ~ length_aa + mol_weight_kda", data=p).fit()
print(both.pvalues.round(3))
# Intercept         0.000
# length_aa         0.700
# mol_weight_kda    0.722
```

Neither looks significant, although length clearly does matter when fitted alone (p < 0.001 in section 4). That is multicollinearity: each predictor’s effect is hidden behind the other.

### 5.6 When equal variance fails: robust standard errors

You do not have to abandon the model. `cov_type` recomputes the standard errors without assuming equal variance. The coefficients stay the same; their uncertainty is corrected.

```python
smf.ols("melting_temp_c ~ gravy + length_aa", data=p).fit(cov_type="HC3")
```

| `cov_type` | Use when |
| --- | --- |
| `"nonrobust"` | the default, assumes equal variance |
| `"HC3"` | unequal variance; the safe general choice |
| `"HAC"` with `maxlags=` | time series with correlated errors |
| `"cluster"` with `groups=` | observations grouped, such as several per patient |

In large economics and epidemiology papers, `HC3` is close to standard practice.

### 5.7 Influential points

One odd observation can move a whole regression. **Cook’s distance** measures how much the fitted line would change if a point were dropped.

```python
influence = full.get_influence()
cooks = influence.cooks_distance[0]

threshold = 4 / len(p)
print("largest Cook's D:", round(cooks.max(), 4))        # 0.0332
print("points above 4/n:", int((cooks > threshold).sum()))   # 15

p.loc[cooks.argsort()[-3:], ["protein_id", "organism", "gravy", "melting_temp_c"]]
```

The largest here is 0.033, far below the usual alarm level of 1, so no single protein is driving the result. The fifteen points above 4/n are worth a glance but nothing more.

`influence.summary_frame()` adds leverage, standardised residuals and DFFITS in one table.

**What to do with an influential point:** check whether it is an error. If it is, fix or remove it and say so. If it is real, keep it, and report the model with and without it. Deleting inconvenient data silently is the oldest way to get a wrong answer that looks right.

### 5.8 The whole check in one function

```python
def check_model(model, data=None):
    """Run the standard diagnostics on a fitted OLS model."""
    from statsmodels.stats.diagnostic import het_breuschpagan
    from statsmodels.stats.stattools import jarque_bera, durbin_watson

    print(f"observations used : {int(model.nobs)}")
    print(f"R-squared         : {model.rsquared:.3f}  (adjusted {model.rsquared_adj:.3f})")
    print(f"Breusch-Pagan p   : {het_breuschpagan(model.resid, model.model.exog)[1]:.4f}"
          "   (high is good: equal variance)")
    print(f"Jarque-Bera p     : {jarque_bera(model.resid)[1]:.4f}"
          "   (high is good: normal residuals)")
    print(f"Durbin-Watson     : {durbin_watson(model.resid):.3f}   (near 2 is good)")
    cooks = model.get_influence().cooks_distance[0]
    print(f"max Cook's D      : {cooks.max():.4f}   (under 1 is fine)")

check_model(full)
```

```text
observations used : 300
R-squared         : 0.830  (adjusted 0.825)
Breusch-Pagan p   : 0.9495   (high is good: equal variance)
Jarque-Bera p     : 0.7209   (high is good: normal residuals)
Durbin-Watson     : 2.221   (near 2 is good)
max Cook's D      : 0.0332   (under 1 is fine)
```

This model passes every check, so its p-values and intervals can be believed.

## 6. ANOVA and post-hoc tests

**ANOVA** (analysis of variance) asks whether three or more group means differ. It is a regression with categorical predictors, viewed from a different angle: instead of coefficients, it reports how much of the total variation each factor accounts for.

### 6.1 One-way ANOVA

Does melting temperature depend on the organism?

```python
model = smf.ols("melting_temp_c ~ C(organism)", data=p).fit()
sm.stats.anova_lm(model, typ=2).round(4)
```

|  | sum\_sq | df | F | PR(>F) |
| --- | --- | --- | --- | --- |
| C(organism) | 6545.63 | 3.0 | 189.72 | <0.0001 |
| Residual | 3404.07 | 296.0 |  |  |

Reading it:

- **sum\_sq** splits the total variation: 6546 units are explained by organism, 3404 remain unexplained.
- **df**: four organisms give three degrees of freedom.
- **F** compares explained variation per degree of freedom against unexplained. Large F means the groups differ relative to the noise within them.
- **PR(>F)** is the p-value.

So at least one organism differs. ANOVA does **not** say which.

### 6.2 Which groups differ? Tukey’s HSD

Comparing every pair separately would inflate the false positive rate. **Tukey’s honest significant difference** compares all pairs while holding the overall error rate at 5%.

```python
from statsmodels.stats.multicomp import pairwise_tukeyhsd

print(pairwise_tukeyhsd(p["melting_temp_c"], p["organism"]))
```

```text
     Multiple Comparison of Means - Tukey HSD, FWER=0.05
==============================================================
 group1      group2     meandiff p-adj   lower   upper  reject
--------------------------------------------------------------
E. coli           Human   0.0392 0.9998  -1.248  1.3264  False
E. coli           Mouse   1.1777 0.1794 -0.3214  2.6768  False
E. coli T. thermophilus  15.1598    0.0 13.3179 17.0017   True
  Human           Mouse   1.1385 0.1229 -0.1926  2.4695  False
  Human T. thermophilus  15.1206    0.0 13.4127 16.8285   True
  Mouse T. thermophilus  13.9821    0.0 12.1093 15.8549   True
--------------------------------------------------------------
```

`reject = True` means the pair differs. Only the thermophile comparisons do, by about 14 to 15 °C. The three mesophiles are indistinguishable, which is the right answer: the dataset made only *T. thermophilus* different.

Each row also carries a confidence interval for the difference, which is more informative than the True/False column.

### 6.3 Two-way ANOVA and interactions

Two factors at once. The `*` fits both main effects and their interaction.

```python
df = pd.read_csv("expression.csv").drop_duplicates().reset_index(drop=True)
gene_cols = list(df.columns[5:])
df[gene_cols] = df.groupby("condition")[gene_cols].transform(lambda c: c.fillna(c.median()))
df["sex"] = df["sex"].str.strip().str.upper().str[0]

model = smf.ols("MKI67 ~ C(condition) * C(sex)", data=df).fit()
sm.stats.anova_lm(model, typ=2).round(4)
```

|  | sum\_sq | df | F | PR(>F) |
| --- | --- | --- | --- | --- |
| C(condition) | 141.40 | 1.0 | 141.69 | <0.0001 |
| C(sex) | 0.78 | 1.0 | 0.79 | 0.3774 |
| C(condition):C(sex) | 0.14 | 1.0 | 0.14 | 0.7059 |
| Residual | 115.77 | 116.0 |  |  |

Condition matters enormously; sex does not; and the interaction (p = 0.71) says the tumour effect is the same size in men and women. That last line is the useful one: it means you can report a single tumour effect rather than one per sex.

### 6.4 Which type of sums of squares?

`typ=1`, `typ=2` or `typ=3` change how the variation is divided when the design is unbalanced (unequal group sizes).

| Type | Use |
| --- | --- |
| 1 | order-dependent; each term gets what is left after the earlier ones. Rarely what you want |
| **2** | each main effect adjusted for the other main effects. **The usual choice** when there is no significant interaction |
| 3 | every term adjusted for all others, interactions included. Use when an interaction matters |

With perfectly balanced groups all three agree. Real data is rarely balanced, so state which you used.

### 6.5 Repeated measures and the non-parametric version

If the same subjects appear more than once, plain ANOVA is wrong: it assumes independent observations. Use `AnovaRM`, or the mixed model in section 9.

```python
from statsmodels.stats.anova import AnovaRM
# AnovaRM(data, depvar="score", subject="patient", within=["timepoint"]).fit()
```

If the residuals are badly non-normal or the groups are small, use the **Kruskal-Wallis** test, a rank-based alternative in SciPy:

```python
from scipy.stats import kruskal

groups = [g["melting_temp_c"].values for _, g in p.groupby("organism")]
kruskal(*groups)        # same conclusion, no normality assumed
```

### 6.6 A worked negative result

Always worth checking that the batches did not create your finding:

```python
sm.stats.anova_lm(smf.ols("MKI67 ~ C(batch)", data=df).fit(), typ=2).round(4)
```

|  | sum\_sq | df | F | PR(>F) |
| --- | --- | --- | --- | --- |
| C(batch) | 2.85 | 2.0 | 0.64 | 0.5276 |
| Residual | 258.89 | 117.0 |  |  |

p = 0.53: MKI67 does not vary by processing batch. Compare the sums of squares with the table in 6.3, where condition accounted for 141 units against batch’s 2.8. **This is the comparison that makes a result believable**: the signal is fifty times larger than the strongest technical artefact you can find.

## 7. Logistic regression

When the outcome is yes or no, linear regression is wrong: it predicts probabilities above 1 and below 0. **Logistic regression** models the log-odds instead, which can take any value, and converts back to a probability between 0 and 1.

### 7.1 Fit it

Can gene expression tell a tumour sample from a normal one?

```python
df["tumour"] = (df["condition"] == "Tumour").astype(int)      # the outcome: 1 or 0

logit = smf.logit("tumour ~ MKI67 + MYC + PTEN + age", data=df).fit()
print(logit.summary().tables[1])
```

```text
==============================================================================
                 coef    std err          z      P>|z|      [0.025      0.975]
------------------------------------------------------------------------------
Intercept    -14.8802      4.503     -3.305      0.001     -23.706      -6.054
MKI67          1.9528      0.387      5.045      0.000       1.194       2.711
MYC            0.3140      0.348      0.904      0.366      -0.367       0.995
PTEN          -0.7374      0.318     -2.321      0.020      -1.360      -0.115
age            0.0070      0.021      0.333      0.739      -0.034       0.048
==============================================================================
```

Two differences from OLS: the test statistic is **z** rather than t, and the coefficients are on the **log-odds** scale, which nobody can interpret directly.

### 7.2 Odds ratios: the number to report

Exponentiating a coefficient turns it into an **odds ratio**: the factor by which the odds of the outcome multiply per one-unit rise in the predictor.

```python
pd.DataFrame({
    "odds_ratio": np.exp(logit.params),
    "ci_low": np.exp(logit.conf_int()[0]),
    "ci_high": np.exp(logit.conf_int()[1]),
    "p": logit.pvalues,
}).round(3)
```

|  | odds\_ratio | ci\_low | ci\_high | p |
| --- | --- | --- | --- | --- |
| Intercept | 0.000 | 0.000 | 0.002 | 0.001 |
| MKI67 | 7.049 | 3.301 | 15.051 | 0.000 |
| MYC | 1.369 | 0.693 | 2.705 | 0.366 |
| PTEN | 0.478 | 0.257 | 0.892 | 0.020 |
| age | 1.007 | 0.967 | 1.049 | 0.739 |

How to say it in a sentence:

- **MKI67: 7.05.** Each extra log2 unit of MKI67 multiplies the odds of being a tumour by about 7 (95% CI 3.3 to 15.1).
- **PTEN: 0.48.** Each extra unit roughly halves the odds. An odds ratio below 1 is protective.
- **age: 1.007.** No effect, and the interval straddles 1.

**The rule:** an odds ratio of 1 means no effect, the way a coefficient of 0 does. If the confidence interval contains 1, the effect is not established.

MYC loses its significance here, although it was clearly different between groups in a simple comparison. That is because MKI67 is in the model and the two are correlated: once you know MKI67, MYC adds little. This is the same “holding the others fixed” logic as section 4.3.

### 7.3 Does the model work at all?

```python
print(f"pseudo R-squared: {logit.prsquared:.3f}")     # 0.583
print(f"LLR p-value:      {logit.llr_pvalue:.2e}")    # 4.47e-20
```

**Pseudo R²** (McFadden’s) is not the share of variance explained and does not reach 1 in practice; 0.2 to 0.4 already indicates a good fit, so 0.58 is strong. The **LLR p-value** tests the whole model against an empty one, like the F-test in OLS.

### 7.4 How well does it classify?

```python
logit.pred_table()
# [[53.,  7.],
#  [ 6., 54.]]
```

Rows are the truth, columns the prediction, at a 0.5 cut-off: 53 normals and 54 tumours called correctly, 13 mistakes out of 120, so 89.2% accuracy.

Be careful with this number: it was measured on the same data the model learned from, so it is optimistic. For an honest estimate, split the data or cross-validate, as scikit-learn does (Data science notes, section 6). **This is exactly the division of labour between the two libraries**: statsmodels tells you which genes matter and by how much; scikit-learn tells you how well the model would do on a new patient.

### 7.5 Predicted probabilities

```python
new = pd.DataFrame({"MKI67": [8.0, 10.5], "MYC": [8.0, 9.5],
                    "PTEN": [8.0, 7.0], "age": [55, 55]})
logit.predict(new).round(3)
# 0    0.094      a typical normal profile
# 1    0.979      a typical tumour profile
```

`.predict()` returns probabilities, not 0/1 labels. Choose your own threshold: 0.5 is the default but rarely the best, and in screening you would use a lower one to catch more cases.

### 7.6 Related models

| Outcome | Function |
| --- | --- |
| Yes/no | `smf.logit`, or `smf.glm(..., family=sm.families.Binomial())` |
| Yes/no, probit link | `smf.probit` |
| Three or more unordered categories | `smf.mnlogit` |
| Ordered categories (mild/moderate/severe) | `OrderedModel` from `statsmodels.miscmodels.ordinal_model` |
| Proportion of successes out of n trials | `glm` with `Binomial()` and a two-column outcome |

### 7.7 Two things that go wrong

**Perfect separation.** If one predictor splits the classes exactly, the maximum likelihood estimate runs off to infinity. Statsmodels warns with `PerfectSeparationError` or reports huge coefficients with huge standard errors. The cure is a penalised fit:

```python
smf.logit("tumour ~ MKI67", data=df).fit_regularized(alpha=1.0)
```

**Too few events.** A rough rule is at least 10 outcomes of the rarer kind per predictor. With 25 tumours you can justify two or three predictors, not ten.

## 8. Generalised linear models: counting things

Counts are not normally distributed. They cannot be negative, they are whole numbers, and their spread grows with their average. Fitting OLS to counts gives impossible predictions and wrong standard errors.

A **generalised linear model** (GLM) keeps the familiar linear formula but swaps in a distribution that suits the data.

| Outcome | Family | Link |
| --- | --- | --- |
| Numeric, symmetric | `Gaussian()` | identity (this is plain OLS) |
| Yes/no | `Binomial()` | logit (this is logistic regression) |
| Counts | `Poisson()` | log |
| Counts, more variable than Poisson allows | `NegativeBinomial()` | log |
| Positive and skewed (costs, times) | `Gamma()` | log |

### 8.1 The data: variants per sample

How many genetic variants does each sample carry, and do tumours carry more?

```python
import sqlite3

con = sqlite3.connect("variants.db")
counts = pd.read_sql_query("""
    SELECT s.sample_id, s.tissue, s.county, s.patient,
           COUNT(v.variant_id) AS n_variants
    FROM samples s
    LEFT JOIN variants v USING(sample_id)
    GROUP BY s.sample_id, s.tissue, s.county, s.patient
""", con)
con.close()

counts.groupby("tissue")["n_variants"].agg(["mean", "var", "count"]).round(2)
```

| tissue | mean | var | count |
| --- | --- | --- | --- |
| Normal | 6.60 | 13.62 | 20 |
| Tumour | 13.40 | 8.78 | 20 |

**Check the mean against the variance.** A Poisson distribution has them equal. Here normal tissue is more variable than its mean and tumour tissue less, which is a mixed picture: section 8.4 tests it properly.

### 8.2 Poisson regression

```python
pois = smf.glm("n_variants ~ C(tissue)", data=counts,
               family=sm.families.Poisson()).fit()
print(pois.summary().tables[1])
```

```text
=======================================================================================
                          coef    std err          z      P>|z|      [0.025      0.975]
---------------------------------------------------------------------------------------
Intercept               1.8871      0.087     21.681      0.000       1.716       2.058
C(tissue)[T.Tumour]     0.7082      0.106      6.660      0.000       0.500       0.917
=======================================================================================
```

### 8.3 Rate ratios: the number to report

The Poisson model uses a log link, so exponentiating a coefficient gives a **rate ratio**: the factor by which the count multiplies.

```python
np.exp(pois.params).round(3)
# Intercept              6.600     the expected count in normal tissue
# C(tissue)[T.Tumour]    2.030     tumours carry 2.03 times as many

np.exp(pois.conf_int()).round(2)
#                      0      1
# C(tissue)[T.Tumour]  1.65   2.50
```

**Tumour samples carry about twice as many variants as normal ones** (rate ratio 2.03, 95% CI 1.65 to 2.50, p < 0.001). Note that the intercept exponentiates to 6.60, exactly the mean count in normal tissue: the model recovers the group means, and the rate ratio 13.40/6.60 = 2.03.

A rate ratio of 1 means no effect, as with odds ratios.

### 8.4 Checking for overdispersion

Poisson assumes the variance equals the mean. When real counts are more scattered than that (**overdispersion**), the coefficients stay about right but the standard errors come out too small, so everything looks more significant than it is.

The quick check is the deviance divided by its degrees of freedom; near 1 is fine, above about 1.5 is a warning.

```python
print(f"deviance / df = {pois.deviance / pois.df_resid:.3f}")     # 1.285
```

1.29 is acceptable, so Poisson is reasonable here. Had it been higher, the **negative binomial** adds a second parameter for the extra spread:

```python
nb = smf.glm("n_variants ~ C(tissue)", data=counts,
             family=sm.families.NegativeBinomial(alpha=0.3)).fit()

print(f"Poisson AIC         {pois.aic:.1f}")     # 213.6
print(f"Negative binomial   {nb.aic:.1f}")       # 233.5
```

The Poisson model has the lower AIC, confirming it is the better choice for this data. Real variant counts across many patients are usually overdispersed, so expect the opposite in practice.

### 8.5 Offsets: when counts cover different amounts

Comparing raw counts is only fair when every unit was observed equally. If one sample were sequenced twice as deeply, or one clinic observed twice as long, it would show more events for that reason alone.

An **offset** handles this: it models the *rate* per unit of exposure instead of the raw count.

```python
# cases per test done, rather than cases alone
ts = pd.read_csv("clinic_cases.csv")

rate_model = smf.glm("cases ~ 1", data=ts, family=sm.families.Poisson(),
                     offset=np.log(ts["tests_done"])).fit()
np.exp(rate_model.params).round(4)
# Intercept   0.2533      about 25 cases per 100 tests
```

The offset must be the **log** of the exposure, because the link is a log. In genomics this is how you correct for sequencing depth; in epidemiology, for population size or person-years.

### 8.6 Shortcuts and other families

```python
smf.poisson("n_variants ~ C(tissue)", data=counts).fit()             # same as the GLM above
smf.negativebinomial("n_variants ~ C(tissue)", data=counts).fit()    # estimates alpha for you

# a proportion out of a known number of trials
# smf.glm("successes + failures ~ x", data=d, family=sm.families.Binomial()).fit()
```

For counts with far more zeros than Poisson expects (many samples with none at all), look at `ZeroInflatedPoisson` and `ZeroInflatedNegativeBinomialP` in `statsmodels.discrete.count_model`.

## 9. Mixed effects models

Ordinary regression assumes every observation is independent. That fails whenever measurements come in **groups**: several samples from one patient, repeated readings on one plate, pupils within a school, plates within a batch.

Ignoring the grouping makes standard errors too small and p-values too generous, because you are claiming more independent information than you really have.

A **mixed effects model** has two kinds of term:

- **Fixed effects**: the things you want to measure, as in any regression (tumour versus normal).
- **Random effects**: the grouping. Instead of one coefficient per patient, the model estimates how much patients vary as a whole, costing one parameter rather than twenty.

### 9.1 The structure in our data

`variants.db` has 40 samples from 20 patients: a tumour and a normal sample from each. Two samples from one patient are more alike than two from different patients, so they are not independent.

```python
counts.groupby("patient").size().head(3)
# patient
# PT01    2
# PT02    2
# PT03    2
```

### 9.2 Fit it

`groups=` names the column that defines the grouping. By default this fits a **random intercept**: each patient gets their own baseline, drawn from a shared distribution.

```python
mixed = smf.mixedlm("n_variants ~ tissue", data=counts, groups=counts["patient"]).fit()
print(mixed.summary())
```

```text
          Mixed Linear Model Regression Results
=========================================================
Model:             MixedLM Dependent Variable: n_variants
No. Observations:  40      Method:             REML
No. Groups:        20      Scale:              9.8210
Min. group size:   2       Log-Likelihood:     -102.6726
Max. group size:   2       Converged:          Yes
Mean group size:   2.0
---------------------------------------------------------
                 Coef. Std.Err.   z   P>|z| [0.025 0.975]
---------------------------------------------------------
Intercept        6.600    0.748 8.820 0.000  5.133  8.067
tissue[T.Tumour] 6.800    0.991 6.862 0.000  4.858  8.742
Group Var        1.379    0.921
=========================================================
```

### 9.3 Reading it

- **Intercept 6.600**: the average count in normal tissue.
- **tissue\[T.Tumour\] 6.800**: tumour samples carry 6.8 more variants on average (95% CI 4.86 to 8.74, p < 0.001). This is the fixed effect, interpreted exactly as in ordinary regression.
- **Group Var 1.379**: how much patients differ from each other, beyond the tumour effect.
- **Scale 9.8210**: the variation left within a patient.
- **No. Groups / group size**: check these. Twenty patients, two samples each, is what we expect.

### 9.4 How much does the grouping matter?

The **intraclass correlation** (ICC) is the share of the total variation that sits between groups:

```python
group_var = mixed.cov_re.iloc[0, 0]        # 1.379
residual_var = mixed.scale                 # 9.821
icc = group_var / (group_var + residual_var)
print(f"ICC = {icc:.3f}")                  # 0.123
```

About 12% of the variation is between patients. An ICC near 0 means the grouping hardly matters; near 1 means observations within a group are nearly identical and the effective sample size is closer to the number of groups than the number of rows.

Compare the two models:

```python
naive = smf.ols("n_variants ~ tissue", data=counts).fit()

print(f"OLS   coefficient {naive.params['tissue[T.Tumour]']:.3f}  se {naive.bse['tissue[T.Tumour]']:.3f}")
print(f"Mixed coefficient {mixed.params['tissue[T.Tumour]']:.3f}  se {mixed.bse['tissue[T.Tumour]']:.3f}")
# OLS   coefficient 6.800  se 1.058
# Mixed coefficient 6.800  se 0.991
```

Same estimate, but the mixed model’s standard error is *smaller*. That is the other half of the story: when the design is paired, accounting for the pairing removes patient-to-patient variation from the comparison and sharpens it. The direction depends on the design; what is not acceptable is ignoring the structure and hoping.

### 9.5 Random slopes

A random intercept lets each patient start from a different level. A **random slope** also lets the effect itself differ between patients.

```python
# each patient gets their own tumour effect as well as their own baseline
smf.mixedlm("n_variants ~ tissue", data=counts, groups=counts["patient"],
            re_formula="~tissue").fit()
```

This needs several observations per patient to estimate. With only two, it will struggle or fail to converge.

### 9.6 When convergence fails

Mixed models are harder to fit than regressions, and a warning is common. Things that help:

- Simplify: drop the random slope and keep the random intercept.
- Scale the predictors to a similar range.
- Try another optimiser: `.fit(method="lbfgs")` or `"powell"`.
- Check you have enough groups. Below about five, treat the grouping as a fixed effect (`+ C(patient)`) instead.
- Use `reml=False` when comparing models with different fixed effects by likelihood.

### 9.7 Which tool for which structure

| Situation | Use |
| --- | --- |
| One measurement per subject | ordinary regression |
| Two measurements per subject | a paired t-test, or a mixed model |
| Several measurements per subject | `mixedlm` |
| Nested grouping (pupils in classes in schools) | `mixedlm` with `vc_formula` |
| Grouped count or yes/no outcomes | `sm.GEE` (population-average), or a Bayesian package |
| Many groups, only the overall effect wanted | `fit(cov_type="cluster", cov_kwds={"groups": ...})` on an OLS |

Statsmodels’ `mixedlm` handles numeric outcomes. For grouped counts or yes/no outcomes, **GEE** is the practical statsmodels answer:

```python
sm.GEE.from_formula("n_variants ~ tissue", groups="patient", data=counts,
                    family=sm.families.Poisson()).fit()
```

## 10. Robust and quantile regression

Ordinary least squares minimises the **squared** error, which makes it exquisitely sensitive to outliers: double an error and its influence quadruples. Two alternatives fix different versions of that problem.

### 10.1 What one bad batch of readings does

Suppose the machine misreported five low-hydrophobicity proteins as melting at 110 °C.

```python
dirty = p.copy()
broken = dirty.nsmallest(5, "gravy").index         # five proteins, lowest GRAVY
dirty.loc[broken, "melting_temp_c"] = 110          # a logging error

print("clean OLS slope:", round(smf.ols("melting_temp_c ~ gravy", p).fit().params["gravy"], 3))
print("dirty OLS slope:", round(smf.ols("melting_temp_c ~ gravy", dirty).fit().params["gravy"], 3))
```

```text
clean OLS slope:  4.299
dirty OLS slope: -1.359
```

**Five rows out of 300 reversed the finding.** The clean data says hydrophobic proteins are more stable; the corrupted version says the opposite, and it will report a confident p-value for it.

### 10.2 Robust regression: RLM

Robust regression gives large residuals less weight, so a handful of bad points cannot dominate.

```python
robust = smf.rlm("melting_temp_c ~ gravy", data=dirty).fit()
print("dirty RLM slope:", round(robust.params["gravy"], 3))     # 3.333
```

It recovers +3.33, close to the true +4.30, from the same corrupted data.

The default weighting is **Huber’s T**: errors inside a threshold count normally, larger ones are downweighted in proportion to their size.

```python
smf.rlm("y ~ x", data=d, M=sm.robust.norms.HuberT()).fit()        # the default
smf.rlm("y ~ x", data=d, M=sm.robust.norms.TukeyBiweight()).fit() # ignores extremes entirely
```

See which points were downweighted:

```python
weights = pd.Series(robust.weights, index=dirty.index)
weights.nsmallest(6).round(3)        # the five corrupted rows should be near zero
```

**What RLM is not.** It is not a licence to skip looking at your data. Run it as a check: if OLS and RLM agree, outliers are not driving your result; if they disagree, go and find out why before choosing.

RLM gives no R² and no F-test, because those assume least squares.

### 10.3 Quantile regression

OLS models the **mean**. Quantile regression models any quantile you choose: the median, the 10th percentile, the 90th.

Two reasons to use it:

- The median is naturally resistant to outliers.
- A predictor may matter more at the top of a distribution than the bottom, which a mean cannot show.

```python
for q in [0.1, 0.5, 0.9]:
    m = smf.quantreg("melting_temp_c ~ gravy", data=p).fit(q=q)
    print(f"q = {q}:  intercept {m.params['Intercept']:6.2f}   gravy {m.params['gravy']:.3f}")
```

```text
q = 0.1:  intercept  44.02   gravy 4.200
q = 0.5:  intercept  48.09   gravy 4.153
q = 0.9:  intercept  57.78   gravy 6.640
```

The intercepts climb, as they must: the 90th percentile of melting temperature is higher than the 10th.

The interesting part is the slope. At the bottom and middle of the distribution it is about 4.2, but among the most heat-stable proteins it rises to 6.6. **Hydrophobicity matters more for the proteins that are already stable.** An OLS model reports a single slope of 4.3 and hides this entirely.

This is the kind of question quantile regression is for: not “does this move the average?” but “does this move the whole distribution, or only one end of it?” In medicine it is used for growth charts and for studying what shifts the worst outcomes rather than the typical one.

### 10.4 Choosing between them

| Situation | Use |
| --- | --- |
| Clean data, assumptions met | `ols` |
| A few suspicious extreme values | `rlm`, and compare with `ols` |
| Outliers that are real and meaningful | keep `ols`, report both with and without |
| Interest in the median, not the mean | `quantreg(q=0.5)` |
| The effect may differ across the distribution | `quantreg` at several q |
| Unequal variance but no outliers | `ols(...).fit(cov_type="HC3")` |

A practical routine: fit OLS, run the diagnostics from section 5, and if Cook’s distance or the residual plot flags something, refit with RLM. Reporting that both agree is itself a useful sentence in a results section.

## 11. Multiple testing correction

Run one test at alpha = 0.05 and you accept a 5% chance of a false positive. Run 20 and you expect one false positive even if nothing is going on. Run 20,000, as a genomics experiment does, and you expect about 1,000.

This is the single most important statistical idea in modern biology, and `statsmodels.stats.multitest` handles it in one line.

### 11.1 The problem, in numbers

```python
# the chance of at least one false positive, by how many tests you run
for n in [1, 10, 20, 100, 20000]:
    print(f"{n:>6} tests: {1 - 0.95 ** n:.4f}")
```

```text
     1 tests: 0.0500
    10 tests: 0.4013
    20 tests: 0.6415
   100 tests: 0.9941
 20000 tests: 1.0000
```

With twenty genes you are more likely than not to find something that is not there.

### 11.2 Test every gene, then correct

```python
from statsmodels.stats.multitest import multipletests
from scipy import stats

rows = []
for gene in gene_cols:
    a = df.loc[df.condition == "Tumour", gene]
    b = df.loc[df.condition == "Normal", gene]
    rows.append((gene, a.mean() - b.mean(), stats.ttest_ind(a, b, equal_var=False).pvalue))

res = pd.DataFrame(rows, columns=["gene", "log2FC", "p"])

for method, name in [("bonferroni", "bonf"), ("fdr_bh", "bh"), ("holm", "holm")]:
    res[name] = multipletests(res["p"], alpha=0.05, method=method)[1]

res.sort_values("p").head(8).round(4)
```

| gene | log2FC | p | bonf | bh | holm |
| --- | --- | --- | --- | --- | --- |
| MKI67 | 2.1988 | 0.0000 | 0.0000 | 0.0000 | 0.0000 |
| MYC | 0.9163 | 0.0000 | 0.0001 | 0.0001 | 0.0001 |
| PTEN | -0.7208 | 0.0002 | 0.0047 | 0.0016 | 0.0042 |
| ERBB2 | 0.5892 | 0.0016 | 0.0330 | 0.0082 | 0.0280 |
| CDKN2A | -0.5489 | 0.0022 | 0.0445 | 0.0089 | 0.0356 |
| VEGFA | 0.5901 | 0.0059 | 0.1182 | 0.0197 | 0.0886 |
| CCND1 | 0.3832 | 0.0259 | 0.5177 | 0.0740 | 0.3624 |
| BRCA1 | -0.2801 | 0.1521 | 1.0000 | 0.3585 | 1.0000 |

```python
for col in ["p", "bonf", "bh", "holm"]:
    print(f"{col:5}: {(res[col] < 0.05).sum()} significant")
# p    : 7 significant
# bonf : 5 significant
# bh   : 6 significant
# holm : 5 significant
```

### 11.3 What the methods do

| Method | Controls | Behaviour | Use when |
| --- | --- | --- | --- |
| `bonferroni` | family-wise error rate: any false positive at all | multiply each p by the number of tests. Simple, very strict | few tests, a false positive is costly |
| `holm` | the same | a step-down version: always at least as powerful as Bonferroni | the default choice when you want FWER |
| `fdr_bh` | false discovery rate: the share of your “hits” that are wrong | far more powerful when many tests are run | **genomics, screening, exploratory work** |
| `fdr_by` | FDR under any dependence | stricter than BH, safe for correlated tests | correlated tests and you want guarantees |

The difference in plain words:

- **Bonferroni and Holm** say: “I want to be 95% sure I have made *no* false claims at all.”
- **Benjamini-Hochberg** says: “I accept that about 5% of my hits will be wrong, in exchange for finding far more of the real ones.”

For a screen that produces a shortlist to test in the lab, BH is the sensible choice: a few false leads cost a little bench time, while missing real genes costs the discovery.

### 11.4 What `multipletests` returns

```python
reject, p_adj, alpha_sidak, alpha_bonf = multipletests(res["p"], alpha=0.05, method="fdr_bh")

res["significant"] = reject            # a True/False array, already thresholded
res.loc[reject, "gene"].tolist()
# ['MKI67', 'MYC', 'PTEN', 'ERBB2', 'CDKN2A', 'VEGFA']
```

The first value is the one to use: it has applied the threshold for you.

### 11.5 Where people go wrong

- **Correcting the wrong family.** The correction applies to all the tests you *ran*, not the ones you chose to report. Testing 20 genes and reporting your favourite 3 uncorrected is the commonest form of p-hacking.
- **Counting only the tests in the final script.** Every model you tried belongs in the family, including the ones you abandoned.
- **Correcting pre-registered single hypotheses.** If you planned one comparison in advance, it does not need correcting.
- **Reporting only the adjusted p.** Report the effect size too. A gene can clear FDR with a biologically meaningless fold change, especially in large studies.

### 11.6 The other half of the picture

CCND1 fails correction here (adjusted p = 0.074) yet the dataset really did raise it by 0.7. That is a **false negative**, and it comes from having 120 samples rather than 500.

Correction does not only remove false positives; it also costs you real findings. The way to get both is a bigger sample, which is section 12.

## 12. Power analysis: how many samples?

**Power** is the chance of detecting an effect that is really there. Four quantities are tied together, and fixing any three fixes the fourth:

- the **effect size** you want to detect
- the **sample size**
- **alpha**, the false positive rate (usually 0.05)
- the **power** (usually set at 0.80)

Do this *before* collecting data. Afterwards, “we were underpowered” explains a null result but cannot rescue it.

### 12.1 Effect size: Cohen’s d

For two groups, the effect size is the difference in means divided by the pooled standard deviation. It has no units, so it is comparable across studies.

```python
def cohens_d(a, b):
    n1, n2 = len(a), len(b)
    pooled_sd = np.sqrt(((n1 - 1) * a.var() + (n2 - 1) * b.var()) / (n1 + n2 - 2))
    return (a.mean() - b.mean()) / pooled_sd

cohens_d(df.loc[df.condition == "Tumour", "MKI67"],
         df.loc[df.condition == "Normal", "MKI67"]).round(2)      # 2.21
```

Conventional labels: 0.2 small, 0.5 medium, 0.8 large. MKI67’s 2.21 is enormous, which is why it was detected so easily.

### 12.2 How much power did we have?

```python
from statsmodels.stats.power import TTestIndPower

analysis = TTestIndPower()
for d in [0.3, 0.5, 0.8]:
    print(f"d = {d}:  power = {analysis.power(effect_size=d, nobs1=60, alpha=0.05):.3f}")
```

```text
d = 0.3:  power = 0.371
d = 0.5:  power = 0.775
d = 0.8:  power = 0.991
```

With 60 per group this study was almost certain to find a large effect, reasonably likely to find a medium one, and would have missed a small effect two times in three.

### 12.3 How many samples do I need?

Leave out the quantity you want and `solve_power` finds it.

```python
for d in [0.2, 0.5, 0.8]:
    n = analysis.solve_power(effect_size=d, power=0.8, alpha=0.05)
    print(f"d = {d}:  {n:.0f} per group")
```

```text
d = 0.2:  393 per group
d = 0.5:   64 per group
d = 0.8:   26 per group
```

**Halving the effect size roughly quadruples the sample needed.** That relationship governs the cost of almost every study.

### 12.4 The CCND1 case

Section 11 left CCND1 just outside significance. Power analysis explains why, and says what would settle it.

```python
d_ccnd1 = cohens_d(df.loc[df.condition == "Tumour", "CCND1"],
                   df.loc[df.condition == "Normal", "CCND1"])

print(f"effect size      : {d_ccnd1:.3f}")                                        # 0.412
print(f"power we had     : {analysis.power(effect_size=d_ccnd1, nobs1=60, alpha=0.05):.3f}")   # 0.610
print(f"n for 80% power  : {analysis.solve_power(effect_size=d_ccnd1, power=0.8, alpha=0.05):.0f} per group")  # 93
```

So the study had a 61% chance of detecting CCND1’s real effect: a coin flip with slightly better odds. About 93 samples per group would have given the standard 80%.

This is how a null result should be reported: not “CCND1 does not differ” but “we had 61% power to detect an effect of this size; a larger study is needed”.

### 12.5 Correcting for multiple tests costs power

If you plan to test 20 genes with a Bonferroni correction, each test runs at alpha = 0.05/20 = 0.0025, and the sample needed rises sharply.

```python
print("alpha 0.05   :", round(analysis.solve_power(effect_size=0.5, power=0.8, alpha=0.05), 0))
print("alpha 0.05/20:", round(analysis.solve_power(effect_size=0.5, power=0.8, alpha=0.05/20), 0))
# alpha 0.05   :  64 per group
# alpha 0.05/20: 122 per group
```

Nearly double. **Decide how many tests you will run at the planning stage**, because it changes how many samples you must collect.

### 12.6 Other designs

```python
from statsmodels.stats.power import FTestAnovaPower, NormalIndPower
from statsmodels.stats.proportion import proportion_effectsize

# ANOVA with 4 groups, medium effect (f = 0.25)
FTestAnovaPower().solve_power(effect_size=0.25, k_groups=4, power=0.8, alpha=0.05)
# 178 in total

# two proportions: 30% versus 15%
es = proportion_effectsize(0.30, 0.15)                # 0.364
NormalIndPower().solve_power(es, power=0.8, alpha=0.05)
# 119 per group
```

| Design | Class |
| --- | --- |
| Two independent means | `TTestIndPower` |
| One mean, or paired means | `TTestPower` |
| Three or more means | `FTestAnovaPower` |
| Two proportions | `NormalIndPower` with `proportion_effectsize` |
| Regression with several predictors | `FTestPower` |

### 12.7 Two warnings

**Do not compute power after the fact from your own observed effect.** “Post-hoc power” calculated from the result you got is a restatement of your p-value and tells you nothing new. Power analysis belongs before the study, with an effect size taken from earlier work, a pilot, or the smallest difference that would actually matter.

**Choose the effect size by what is meaningful, not what is convenient.** The right question is “how small a difference would still change what we do?”, and then power the study for that.

## 13. Time series

Data collected over time breaks the independence assumption: this month resembles last month. Statsmodels’ `tsa` module handles it.

We use `clinic_cases.csv`: 84 monthly case counts from 2019 to 2025. Because it was simulated, we know the truth, and can check whether the methods recover it: **a rise of about 0.9 cases a month and a yearly cycle peaking mid-year**.

### 13.1 Load it properly

Time series tools need a proper date index with a stated frequency.

```python
ts = pd.read_csv("clinic_cases.csv", parse_dates=["month"]).set_index("month")
ts.index.freq = "MS"          # MS = month start. Without this you get warnings
ts.head(3)
```

| month | cases | tests\_done |
| --- | --- | --- |
| 2019-01-01 | 90 | 327 |
| 2019-02-01 | 120 | 539 |
| 2019-03-01 | 136 | 419 |

### 13.2 The three parts of a series

Almost any series splits into **trend** (the long movement), **seasonality** (a repeating cycle) and **residual** (the rest).

```python
from statsmodels.tsa.seasonal import seasonal_decompose

decomp = seasonal_decompose(ts["cases"], model="additive", period=12)
decomp.plot()
plt.show()
```

`period=12` says the cycle repeats every twelve observations. Use `model="multiplicative"` instead when the seasonal swing grows with the level, which is common for sales and for epidemic counts.

Read the numbers out:

```python
print("trend at the start:", round(decomp.trend.dropna().iloc[0], 1))     # 127.8
print("trend at the end:  ", round(decomp.trend.dropna().iloc[-1], 1))    # 192.0

decomp.seasonal.groupby(decomp.seasonal.index.month).mean().round(1)
```

```text
month:  1     2     3     4     5     6     7     8     9    10    11    12
     -31.7 -16.0   2.5  19.4  28.4  36.2  38.4  13.2  -0.5 -25.1 -29.9 -35.0
```

The decomposition recovers both built-in patterns: a climb from 128 to 192 over seven years, and a swing of about 70 cases between the July peak and the December trough. **That seasonal column is operationally useful on its own**: it says staff and supplies should be heaviest from May to July.

`STL` is a more flexible modern alternative: `from statsmodels.tsa.seasonal import STL; STL(ts["cases"], period=12).fit()`.

### 13.3 Stationarity

Most models require a **stationary** series: constant mean, constant variance, no trend. The **augmented Dickey-Fuller** test checks it, with the null hypothesis “not stationary”, so a **low** p-value is the good result.

```python
from statsmodels.tsa.stattools import adfuller

stat, p_value, *_ = adfuller(ts["cases"])
print(f"ADF statistic {stat:.3f}, p = {p_value:.4f}")     # 0.296, p = 0.9772
```

p = 0.98: not stationary, as expected, because the series trends upward.

**Differencing** fixes it: model the change from one month to the next instead of the level.

```python
stat, p_value, *_ = adfuller(ts["cases"].diff().dropna())
print(f"after differencing: {stat:.3f}, p = {p_value:.4f}")   # -7.871, p < 0.0001
```

One difference is enough. That is the `d = 1` in the model below.

### 13.4 ACF and PACF

The **autocorrelation function** shows how strongly each month resembles the months before it.

```python
from statsmodels.graphics.tsaplots import plot_acf, plot_pacf

fig, axes = plt.subplots(1, 2, figsize=(13, 4))
plot_acf(ts["cases"], lags=24, ax=axes[0])
plot_pacf(ts["cases"], lags=24, ax=axes[1])
plt.tight_layout(); plt.show()
```

A spike at lag 12 confirms the yearly cycle. Bars inside the shaded band are indistinguishable from zero. Traditionally the ACF and PACF shapes are used to choose the model’s orders; in practice most people now compare a few candidates by AIC.

### 13.5 SARIMA: forecasting

**SARIMA** combines autoregression (AR), differencing (I) and moving average (MA), with a seasonal copy of each.

- `order=(p, d, q)`: non-seasonal AR terms, differences, MA terms.
- `seasonal_order=(P, D, Q, s)`: the same, repeating every `s` periods.

Hold the last 12 months back so the forecast can be checked against data the model never saw.

```python
from statsmodels.tsa.statespace.sarimax import SARIMAX

train, test = ts["cases"][:-12], ts["cases"][-12:]

model = SARIMAX(train, order=(1, 1, 1), seasonal_order=(1, 1, 1, 12)).fit(disp=False)
print(f"AIC {model.aic:.1f}")        # 479.2
```

### 13.6 Forecast and judge it

```python
forecast = model.get_forecast(steps=12)
predicted = forecast.predicted_mean
bounds = forecast.conf_int()

mae = np.mean(np.abs(predicted.values - test.values))
mape = np.mean(np.abs(predicted.values - test.values) / test.values) * 100
covered = ((test.values >= bounds.iloc[:, 0].values) &
           (test.values <= bounds.iloc[:, 1].values)).mean()

print(f"MAE  {mae:.2f} cases")        # 11.08
print(f"MAPE {mape:.1f}%")            # 5.8%
print(f"inside the 95% band: {covered:.0%}")   # 100%
```

Out by about 11 cases a month, or 5.8%, and every actual value fell inside the prediction band.

**Always compare against a naive forecast**, or you cannot tell whether the model earned its complexity. The obvious baseline for seasonal data is “the same month last year”:

```python
naive = train.iloc[-12:].values
print(f"seasonal naive MAE: {np.mean(np.abs(naive - test.values)):.2f}")   # 17.83
```

SARIMA’s 11.1 beats the naive 17.8, so it is worth having.

```python
fig, ax = plt.subplots(figsize=(11, 4))
train.plot(ax=ax, label="training data")
test.plot(ax=ax, label="actual", color="black")
predicted.plot(ax=ax, label="forecast", color="red")
ax.fill_between(bounds.index, bounds.iloc[:, 0], bounds.iloc[:, 1], color="red", alpha=0.15)
ax.set(title="SARIMA(1,1,1)(1,1,1,12): 12-month forecast", ylabel="cases")
ax.legend(); plt.tight_layout(); plt.show()
```

### 13.7 Check the residuals

A good model leaves residuals with no pattern. The **Ljung-Box** test asks whether any autocorrelation remains; a high p-value is good.

```python
from statsmodels.stats.diagnostic import acorr_ljungbox

acorr_ljungbox(model.resid[13:], lags=[12], return_df=True).round(4)
#     lb_stat  lb_pvalue
# 12  10.4992     0.5723
```

p = 0.57: nothing left to extract. `model.plot_diagnostics(figsize=(11, 7))` draws the four standard checks in one go.

Skip the first few residuals (`[13:]`), because differencing makes them meaningless.

### 13.8 The simpler model that nearly matches

Before reaching for SARIMA, try ordinary regression with a time counter and month dummies. It is easier to explain and often nearly as good.

```python
tt = ts.reset_index()
tt["t"] = np.arange(len(tt))
tt["m"] = tt["month"].dt.month

linear = smf.ols("cases ~ t + C(m)", data=tt.iloc[:-12]).fit()
print(f"R-squared {linear.rsquared:.3f}")                    # 0.918
print(f"trend {linear.params['t']:.3f} cases per month")     # 0.927

linear_mae = np.mean(np.abs(linear.predict(tt.iloc[-12:]).values - test.values))
print(f"MAE {linear_mae:.2f}")                               # 11.22
```

MAE 11.22 against SARIMA’s 11.08: effectively a tie. And the slope, 0.927 cases a month, recovers the 0.9 that was built into the data, with a p-value and a confidence interval attached.

**The lesson is general.** The interpretable model gave the same accuracy and answered the policy question directly: cases are rising by about one a month. Reach for SARIMA when the autocorrelation structure itself matters, or when a plain trend plus season does not fit.

### 13.9 The rest of the module

| Need | Tool |
| --- | --- |
| Automatic order selection | `pmdarima.auto_arima` (a separate package) |
| Exponential smoothing | `sm.tsa.ExponentialSmoothing`, `ETSModel` |
| Several series that influence each other | `sm.tsa.VAR` |
| Does X help predict Y? | `grangercausalitytests` |
| Unequal variance over time (finance) | `arch` package |
| Breaks in the series | `sm.tsa.MarkovRegression` |

### 13.10 Three traps

- **Never split a time series randomly.** Training on the future to predict the past flatters the model enormously. Always split by date.
- **Mind the index.** Without `freq`, forecasts come back with integer labels instead of dates.
- **Forecasts widen fast.** Twelve months ahead is reasonable here; sixty months would have intervals so wide as to be useless, and the model cannot know about anything new.

## 14. Workflow, mistakes and exercises

### 14.1 A working order

1. **Write the question first**, in words, before touching a model. “Does tissue type change variant count, allowing for repeat sampling of the same patient?” tells you the model; “analyse the variants” does not.
2. **Plot the data.** A scatter plot or boxplot catches most problems faster than any test.
3. **Choose the model from the outcome**, not from habit:

| The outcome is | Model |
| --- | --- |
| A continuous measurement | `ols` |
| Yes / no | `logit` |
| A count | `poisson`, or `negativebinomial` if overdispersed |
| A count over different exposures | Poisson with an `offset` |
| Measurements grouped by patient, site or batch | `mixedlm` |
| A measurement over time | `tsa` models or OLS with time terms |
| Outliers you cannot remove | `rlm` |
| A quantile, not the mean | `quantreg` |

4. **Fit, then check the assumptions** (section 5) before reading any p-value.
5. **Report the effect size with its confidence interval**, and the p-value after it. `params` and `conf_int()` matter more than `pvalues`.
6. **Correct for multiple testing** if you ran many tests (section 11).
7. **Write the sentence a reader needs**: the estimate, its interval, the n, and the model. “Tumour samples carried 2.03 times as many variants (95% CI 1.65 to 2.50, Poisson regression, n = 120)” is a complete result.

### 14.2 Mistakes that cost people papers

**Reading p-values before checking assumptions.** A p-value from a model whose assumptions fail is not a small number about biology; it is a small number about the model.

**Treating p > 0.05 as proof of no effect.** It means you did not detect one. Section 12.4 shows CCND1: a real effect, missed, with 61% power.

**Ignoring the grouping in the data.** Repeated measurements on the same patient are not independent. Section 9 showed the standard error change; in more unbalanced data the estimate itself moves.

**Stepwise selection.** Adding and dropping predictors by p-value invalidates every p-value that comes out. Choose predictors from subject knowledge, or use regularisation (scikit-learn), and report what you did.

**Confusing `C(x)` with a numeric predictor.** Coding tissue as 0/1/2 and leaving it numeric forces the model to assume equal steps between categories. Wrap categories in `C()`.

**Reporting R² from a logistic or Poisson model.** Those models have no R²; the pseudo-R² is a different quantity and is always smaller.

**Extrapolating.** A model fitted on proteins of 100 to 600 amino acids says nothing about one of 3,000.

**Letting the computer decide what matters.** Statistical significance is not importance. A difference of 0.01 °C can be significant with enough samples and still be irrelevant.

### 14.3 A diagnostic function to keep

```python
def report(model, name="model"):
    """Print the numbers worth reading from any fitted statsmodels result."""
    print(f"=== {name} ===")
    print(f"n = {int(model.nobs)}")
    summary = pd.DataFrame({
        "estimate": model.params,
        "ci_low": model.conf_int()[0],
        "ci_high": model.conf_int()[1],
        "p": model.pvalues,
    })
    print(summary.round(4))
    if hasattr(model, "rsquared"):
        print(f"R-squared {model.rsquared:.3f}   AIC {model.aic:.1f}")
    else:
        print(f"AIC {model.aic:.1f}")
```

It works on OLS, GLM, logit and mixed models alike, because they share the same attribute names.

### 14.4 Exercises

The datasets are the ones from section 0. Answers are in the notebook.

**1. Simple regression.** Using `proteins.csv`, fit `melting_temp_c ~ isoelectric_point`. Is the slope significant? Compare its R² with the GRAVY model from section 3 and say which predictor matters more.

**2. Build up a model.** Starting from `melting_temp_c ~ gravy`, add `C(organism)`, then `length_aa`, then `C(location)`. Report AIC at each step and say which additions earned their place.

**3. Diagnostics.** Fit `mol_weight_kda ~ length_aa` and run the four checks from section 5. One assumption will fail clearly; identify it and say what you would do.

**4. ANOVA.** In `cells.csv`, test whether the T-cell marker `CD3E` differs across the three values of `true_type`, then run Tukey HSD. Which pairs differ, and does that match what the marker is supposed to do?

**5. Logistic regression.** Using `expression.csv`, predict `condition` from `TP53` and `age` alone. Report the odds ratios and the accuracy, and compare with section 7’s four-gene model.

**6. Counts.** Using `variants.db`, model variant counts per sample with `tissue` and `C(county)` as predictors. Check for overdispersion, decide between Poisson and negative binomial, and say what the county coefficients tell you.

**7. Multiple testing.** Test all 20 genes in `expression.csv` for a difference by `sex` rather than condition. How many pass raw p < 0.05, and how many survive BH correction? What does that tell you?

**8. Power.** You plan a follow-up study of CCND1. Using the effect size from section 12.4, how many samples per group do you need for 90% power at alpha = 0.01?

**9. Time series.** Using `clinic_cases.csv`, refit the SARIMA model holding back 24 months instead of 12. Does the MAE get worse? Compare the first twelve forecast months with the last twelve, and say what the answer tells you about judging a model on one holdout window.

**10. Put it together.** Choose any question you like from these datasets, pick the model, check the assumptions, and write a single paragraph of results of the kind that would appear in a paper.

### 14.5 Where to go next

- **The official documentation** at `statsmodels.org` has an example page for every model, and its user guide is unusually good.
- **For prediction rather than explanation**, move to scikit-learn: it has cross-validation, regularisation and pipelines, and does not pretend to give inference.
- **For Bayesian versions** of these models, look at `PyMC` or `bambi`; `bambi` uses the same formula syntax you have learned here.
- **For survival analysis** (time until an event), `lifelines` is friendlier than statsmodels’ `duration` module.

The formula syntax, the summary tables and the diagnostic habits in these notes transfer directly to R, which is where most of these methods were written first.
