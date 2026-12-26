# Notebooks

Ten Jupyter notebooks, one per section of the main notes. Every code cell is short
and has an explanation above it, so you can read, run and change one idea at a time.

## Running them

```bash
pip install notebook nbclassic numpy pandas scipy matplotlib seaborn scikit-learn
cd notebooks
jupyter nbclassic
```

Your browser opens at `http://localhost:8888`. Press **Shift+Enter** to run a cell.

For JupyterLab instead: `pip install jupyterlab` then `jupyter lab`.

No Python on your machine? Upload the notebooks to
[Google Colab](https://colab.research.google.com) and they run in a browser.

## Run this one first

`00_setup_and_data.ipynb` builds the five practice datasets that every other
notebook loads. Run it from top to bottom once. It writes the files into
whichever folder you started Jupyter from.

(Copies of the finished datasets are in `../data/` if you would rather not
generate them.)

| Notebook | Covers |
| --- | --- |
| `00_setup_and_data.ipynb` | builds the datasets, explained step by step |
| `01_python.ipynb` | Python: types, loops, functions, collections, OOP, exceptions, files |
| `02_statistics.ipynb` | averages, spread, probability, distributions, tests, linear algebra, calculus |
| `03_numpy_pandas.ipynb` | arrays, DataFrames, cleaning, reshaping, grouping, EDA |
| `04_visualisation.ipynb` | Matplotlib and Seaborn: every common chart type |
| `05_sql.ipynb` | SQL on a real variant database: joins, grouping, CTEs, window functions |
| `06_machine_learning.ipynb` | regression, classification, overfitting, evaluation, clustering, PCA |
| `07_deep_learning.ipynb` | a neural network built from scratch, then CNNs, RNNs and attention |
| `08_tools.ipynb` | Jupyter, Colab, VS Code, Git, dashboards |
| `09_projects.ipynb` | six complete projects, question to finding |

## How to work through them

- Run every cell in order the first time. Then change the numbers and run again:
  that is where the learning happens.
- Each notebook ends with exercises, followed by a cell holding the answers.
  Try them before looking.
- If results stop making sense, use **Kernel > Restart & Run All**. Cells run out
  of order are the commonest source of confusion.
- `07_deep_learning.ipynb` checks whether PyTorch is installed and skips those
  cells politely if not. Run it in Colab to try them.

The statsmodels notebook lives with its own notes, in `../../statsmodels_notes/`,
together with copies of the datasets it needs.
