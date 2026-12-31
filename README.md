# Programming notes

Teaching notes written to be read and run. Each set comes as markdown (rendered
here on GitHub), a Word file, a PDF, and — where the material is code — Jupyter
notebooks with the datasets they need. Open any folder and GitHub renders
its notes.

Wafula Juma · December 2026

| Folder | Covers |
| --- | --- |
| [`data_science_notes/`](data_science_notes/) | Python, statistics, pandas and NumPy, visualisation, SQL, machine learning, deep learning, tools, and six complete projects. Ten notebooks and five practice datasets built around genomics and proteomics examples. |
| [`statsmodels_notes/`](statsmodels_notes/) | Statistical inference: regression summaries, assumption checks, ANOVA, logistic and count models, mixed effects, robust and quantile regression, multiple testing correction, power analysis and time series forecasting. One notebook, all datasets included. |
| [`django_notes/`](django_notes/) | Django from installation to deployment: models, views, templates, the ORM, forms, authentication, the admin, REST APIs and testing. |
| [`sql_notes/`](sql_notes/) | SQL from a first `SELECT` to joins, aggregation, subqueries, CTEs, window functions, indexing and query planning. |
| [`rust_notes/`](rust_notes/) | Rust from installation to production, following an eleven-phase roadmap: fundamentals, ownership and borrowing, data structures, error handling and testing, advanced features, concurrency and async, systems programming, backend APIs, Rust for AI, and deployment. Interactive notebooks that run Rust, saved with their output. |

## Running the notebooks

```bash
pip install notebook nbclassic numpy pandas scipy matplotlib seaborn scikit-learn statsmodels
cd data_science_notes/notebooks
jupyter nbclassic
```

Press **Shift+Enter** to run a cell. Each notebook ends with exercises followed by
a cell holding the answers; the statsmodels notebook keeps its datasets in its own
folder, so it runs from there with no setup.

The Rust notebooks use a Rust kernel instead of Python; `rust_notes/README.md` explains how to set it up.

No Python installed? Upload any notebook to
[Google Colab](https://colab.research.google.com) and it runs in a browser.

## A note on the numbers

Every figure quoted in these notes came from an actual run of the code beside it,
on the datasets in this repository. The datasets use a fixed random seed, so your
output will match.
