# Programming notes

Teaching notes written to be read and run. Each set comes as markdown (rendered
here on GitHub), a Word file, a PDF, and — where the material is code — Jupyter
notebooks with the datasets they need.

Wafula Juma · December 2026

| Folder / file | Covers |
| --- | --- |
| [`data_science_notes/`](data_science_notes/) | Python, statistics, pandas and NumPy, visualisation, SQL, machine learning, deep learning, tools, and six complete projects. Ten notebooks and five practice datasets built around genomics and proteomics examples. |
| [`statsmodels_notes/`](statsmodels_notes/) | Statistical inference: regression summaries, assumption checks, ANOVA, logistic and count models, mixed effects, robust and quantile regression, multiple testing correction, power analysis and time series forecasting. One notebook, all datasets included. |
| `Django notes from basics to advanced.*` | Django from installation to deployment. |
| `SQL notes from basics to advanced.*` | SQL from a first `SELECT` to window functions and query planning. |

## Running the notebooks

```bash
pip install notebook nbclassic numpy pandas scipy matplotlib seaborn scikit-learn statsmodels
cd data_science_notes/notebooks
jupyter nbclassic
```

Press **Shift+Enter** to run a cell. Each notebook ends with exercises followed by
a cell holding the answers; the statsmodels notebook keeps its datasets in its own
folder, so it runs from there with no setup.

No Python installed? Upload any notebook to
[Google Colab](https://colab.research.google.com) and it runs in a browser.

## A note on the numbers

Every figure quoted in these notes came from an actual run of the code beside it,
on the datasets in this repository. The datasets use a fixed random seed, so your
output will match.
