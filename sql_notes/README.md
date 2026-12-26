# SQL notes: from basics to advanced

Wafula Juma · December 2026

> The Word and PDF versions of these notes are in this folder. For using a database from Python, see the [Django notes](../django_notes/) and the SQL section of the [data science notes](../data_science_notes/).

## 1. Introduction

SQL (Structured Query Language) is the standard language for storing, reading and changing data in relational databases. These notes teach it in 17 steps, from installing a database to tuning queries, using one running example: a school database called `shule`.

### Key terms

- **Data**: raw facts, such as a learner’s name or a mark of 78.
- **Database**: an organised collection of related data stored so it can be found and updated quickly.
- **DBMS (Database Management System)**: the software that stores the data and answers requests. Examples: SQLite, MySQL, MariaDB, PostgreSQL, Microsoft SQL Server, Oracle.
- **Relational database**: data is kept in **tables** that are linked to each other through shared values (keys).
- **Table (relation)**: a grid of rows and columns about one kind of thing, such as `students`.
- **Row (record, tuple)**: one item in a table, such as one learner.
- **Column (field, attribute)**: one property of every row, such as `date_of_birth`.
- **Query**: a request written in SQL, such as “list all Grade 9 learners”.

### Example table: `students`

| student\_id | first\_name | last\_name | gender | class\_id | date\_of\_birth |
| --- | --- | --- | --- | --- | --- |
| 1 | Amani | Otieno | M | 3 | 2012-04-15 |
| 2 | Wanjiru | Kamau | F | 3 | 2012-09-02 |
| 3 | Halima | Abdi | F | 4 | 2011-12-20 |

### The parts of SQL

| Group | Purpose | Main commands |
| --- | --- | --- |
| DDL: Data Definition Language | Build and change the structure | CREATE, ALTER, DROP, TRUNCATE |
| DML: Data Manipulation Language | Add, change and remove rows | INSERT, UPDATE, DELETE |
| DQL: Data Query Language | Read data | SELECT |
| DCL: Data Control Language | Give or remove permissions | GRANT, REVOKE |
| TCL: Transaction Control Language | Group changes safely | BEGIN, COMMIT, ROLLBACK, SAVEPOINT |

### Which database should I learn on?

| DBMS | Best for | Cost |
| --- | --- | --- |
| SQLite | Learning, mobile apps, small sites; the whole database is one file; no server to install | Free |
| MySQL / MariaDB | Websites and school or business systems; very common with PHP and shared hosting | Free (community edition) |
| PostgreSQL | Serious applications, data analysis, and Django projects in production | Free |
| SQL Server, Oracle | Large companies and banks | Paid (free developer editions exist) |

Start with **SQLite** for sections 3 to 9, then move to **PostgreSQL** or **MySQL** for sections 10 to 16, which use server features (users, procedures, backups).

### How to read these notes

- SQL keywords are written in CAPITALS (`SELECT`) and names in lower case (`students`). SQL does not require this; it just makes code easier to read.
- Every statement ends with a semicolon `;`.
- Comments start with `--` (one line) or sit between `/* */` (several lines).
- Where SQLite, MySQL and PostgreSQL differ, a note shows each version.
- Type every example yourself. Reading SQL is not enough to learn it.

## 2. Installations

You need one database engine and, optionally, a graphical tool. Install SQLite first (5 minutes). Add PostgreSQL or MySQL when you reach section 10. The versions current in December 2026 are PostgreSQL 18 and MySQL 8.4 LTS; any newer version works with these notes.

### 2.1 SQLite

**Windows**

1. Go to sqlite.org/download.html and, under *Precompiled Binaries for Windows*, download the **sqlite-tools-win-x64** zip file.
2. Create the folder `C:\sqlite` and extract the zip into it (you should see `sqlite3.exe`).
3. Add `C:\sqlite` to PATH: Start, type **Environment Variables**, open *Edit the system environment variables*, click **Environment Variables**, select **Path** under *User variables*, click **Edit**, then **New**, type `C:\sqlite`, and click OK three times.
4. Open a **new** Command Prompt and check:

```
sqlite3 --version
```

**Linux (Ubuntu/Debian)**

```
sudo apt update
sudo apt install sqlite3
sqlite3 --version
```

**macOS**: SQLite is already installed. For a newer version, install Homebrew from brew.sh and run `brew install sqlite`.

**Create and open a database** (the file is created if it does not exist):

```
sqlite3 shule.db
```

Useful SQLite dot-commands (no semicolon):

```
.headers on      -- show column names
.mode column     -- line results up in columns
.tables          -- list tables
.schema students -- show how a table was created
.read file.sql   -- run SQL saved in a file
.quit            -- leave
```

**Graphical tool**: install **DB Browser for SQLite** from sqlitebrowser.org (Windows, macOS, Linux: `sudo apt install sqlitebrowser`). It lets you see tables and run SQL in the *Execute SQL* tab.

### 2.2 MySQL

**Windows**

1. Go to dev.mysql.com/downloads, choose **MySQL Community Server**, select version **8.4 LTS**, and download the **Windows MSI installer**.
2. Run it and choose the *Typical* setup. In the configuration step, keep port **3306**, set a strong **root password**, and write it down.
3. Tick *Start the MySQL Server at System Startup*.
4. Also download and install **MySQL Workbench** (the graphical tool) from the same downloads page.
5. Add `C:\Program Files\MySQL\MySQL Server 8.4\bin` to PATH (same steps as SQLite above).

Alternative for beginners: **XAMPP** (apachefriends.org) installs MariaDB, a MySQL-compatible database, together with phpMyAdmin.

**Linux (Ubuntu/Debian)**

```
sudo apt update
sudo apt install mysql-server
sudo systemctl start mysql
sudo systemctl enable mysql
sudo mysql_secure_installation
```

**macOS**

```
brew install mysql
brew services start mysql
mysql_secure_installation
```

**Log in and test**

```
mysql -u root -p
```

```sql
SHOW DATABASES;
CREATE DATABASE shule;
USE shule;
SHOW TABLES;
DESCRIBE students;
EXIT;
```

On Ubuntu, the first login may need `sudo mysql` because root uses the system account at first.

### 2.3 PostgreSQL

**Windows**

1. Go to postgresql.org/download/windows and click **Download the installer** (provided by EDB).
2. Choose version **18** for Windows x86-64 and run it.
3. Keep all components ticked: **PostgreSQL Server**, **pgAdmin 4**, **Stack Builder** and **Command Line Tools**.
4. Set a password for the `postgres` superuser and write it down. Keep port **5432**.
5. Add `C:\Program Files\PostgreSQL\18\bin` to PATH.

**Linux (Ubuntu/Debian)**

```
sudo apt update
sudo apt install postgresql postgresql-contrib
sudo systemctl start postgresql
sudo systemctl enable postgresql
sudo -u postgres psql
```

**macOS**: install **Postgres.app** from postgresapp.com (simplest), or:

```
brew install postgresql@18
brew services start postgresql@18
```

**Log in and test**

```
psql -U postgres
```

```sql
CREATE DATABASE shule;
```

Useful `psql` commands (backslash, no semicolon):

```
\l            -- list databases
\c shule      -- connect to shule
\dt           -- list tables
\d students   -- describe a table
\i file.sql   -- run a file
\q            -- quit
```

**Graphical tool**: **pgAdmin 4** comes with the Windows installer. On Linux and macOS, download it from pgadmin.org.

### 2.4 Tools that work with every database

| Tool | What it does | Where to get it |
| --- | --- | --- |
| DBeaver Community | One free graphical tool for SQLite, MySQL, PostgreSQL and more | dbeaver.io |
| VS Code + SQLTools extension | Write and run SQL inside your code editor | code.visualstudio.com, then the Extensions tab |
| DB Fiddle / SQLite Online | Practise in a web browser, even on a phone; no install | db-fiddle.com, sqliteonline.com |

### 2.5 Check your installation

| Database | Version check | Default port |
| --- | --- | --- |
| SQLite | `sqlite3 --version` | none (a file) |
| MySQL | `mysql --version` | 3306 |
| PostgreSQL | `psql --version` | 5432 |

If a command is “not recognised”, the program’s `bin` folder is not on PATH, or the terminal was opened before you changed PATH. Close it and open a new one.

## 3. Creating databases and tables (DDL)

A table is defined by its columns, each column’s data type, and the rules (constraints) its values must follow.

### 3.1 Creating and removing a database

```sql
CREATE DATABASE shule;          -- MySQL and PostgreSQL
USE shule;                      -- MySQL: switch to it
-- PostgreSQL: \c shule
-- SQLite: the database is the file you opened (sqlite3 shule.db)

DROP DATABASE shule;            -- deletes everything in it. Be careful.
```

### 3.2 Common data types

| Kind of data | Standard / PostgreSQL | MySQL | SQLite | Example |
| --- | --- | --- | --- | --- |
| Whole number | INTEGER, BIGINT | INT, BIGINT | INTEGER | 42 |
| Exact decimal (money, marks) | NUMERIC(8,2) | DECIMAL(8,2) | NUMERIC | 1500.50 |
| Approximate decimal | REAL, DOUBLE PRECISION | FLOAT, DOUBLE | REAL | 3.14159 |
| Short text with a limit | VARCHAR(50) | VARCHAR(50) | TEXT | ‘Wanjiru’ |
| Fixed-length text | CHAR(1) | CHAR(1) | TEXT | ‘F’ |
| Long text | TEXT | TEXT | TEXT | a comment |
| True/false | BOOLEAN | BOOLEAN (stored as 0/1) | INTEGER 0/1 | TRUE |
| Date | DATE | DATE | TEXT ‘YYYY-MM-DD’ | ‘2012-04-15’ |
| Date and time | TIMESTAMP | DATETIME | TEXT | ‘2027-01-05 08:00:00’ |

Use `NUMERIC`/`DECIMAL` for money, never `FLOAT`: floating-point numbers store values like 0.1 approximately.

### 3.3 Constraints

| Constraint | Meaning |
| --- | --- |
| PRIMARY KEY | Uniquely identifies each row; cannot be NULL or repeated |
| FOREIGN KEY ... REFERENCES | Value must exist in another table’s key |
| NOT NULL | A value is required |
| UNIQUE | No two rows may share this value |
| DEFAULT | Value used when none is given |
| CHECK | Value must pass a test, such as `score BETWEEN 0 AND 100` |

### 3.4 The `shule` schema

This version runs as written on SQLite, where `INTEGER PRIMARY KEY` numbers rows automatically. Two changes for the other databases:

- **PostgreSQL**: write each key as `INTEGER GENERATED BY DEFAULT AS IDENTITY PRIMARY KEY` so rows are numbered automatically (the older `SERIAL` type also works).
- **MySQL**: write each key as `INT AUTO_INCREMENT PRIMARY KEY`, and put foreign keys at the end of the table, for example `FOREIGN KEY (class_id) REFERENCES classes(class_id)`, because older MySQL versions ignore `REFERENCES` written beside a column.

```sql
CREATE TABLE classes (
    class_id     INTEGER PRIMARY KEY,
    class_name   VARCHAR(20) NOT NULL UNIQUE,     -- e.g. 'Grade 9 East'
    grade        INTEGER NOT NULL CHECK (grade BETWEEN 1 AND 12)
);

CREATE TABLE teachers (
    teacher_id   INTEGER PRIMARY KEY,
    tsc_number   VARCHAR(10) UNIQUE,
    first_name   VARCHAR(30) NOT NULL,
    last_name    VARCHAR(30) NOT NULL,
    phone        VARCHAR(15),
    hired_on     DATE
);

CREATE TABLE students (
    student_id    INTEGER PRIMARY KEY,
    adm_no        VARCHAR(10) NOT NULL UNIQUE,
    first_name    VARCHAR(30) NOT NULL,
    last_name     VARCHAR(30) NOT NULL,
    gender        CHAR(1) CHECK (gender IN ('M','F')),
    date_of_birth DATE,
    class_id      INTEGER REFERENCES classes(class_id),
    fees_balance  NUMERIC(10,2) DEFAULT 0
);

CREATE TABLE subjects (
    subject_id   INTEGER PRIMARY KEY,
    subject_name VARCHAR(40) NOT NULL UNIQUE,
    teacher_id   INTEGER REFERENCES teachers(teacher_id)
);

CREATE TABLE marks (
    mark_id      INTEGER PRIMARY KEY,
    student_id   INTEGER NOT NULL REFERENCES students(student_id),
    subject_id   INTEGER NOT NULL REFERENCES subjects(subject_id),
    term         INTEGER NOT NULL CHECK (term IN (1,2,3)),
    year         INTEGER NOT NULL,
    score        NUMERIC(5,2) CHECK (score BETWEEN 0 AND 100),
    UNIQUE (student_id, subject_id, term, year)  -- one mark per subject per term
);
```

SQLite checks foreign keys only after you run `PRAGMA foreign_keys = ON;` in each session.

In PostgreSQL, after inserting rows with your own id numbers (as in 4.2), move the counter past them before adding rows without ids: `SELECT setval(pg_get_serial_sequence('students','student_id'), (SELECT MAX(student_id) FROM students));`

### 3.5 Changing a table: ALTER TABLE

```sql
ALTER TABLE students ADD COLUMN email VARCHAR(80);
ALTER TABLE students RENAME COLUMN email TO parent_email;
ALTER TABLE students DROP COLUMN parent_email;
ALTER TABLE teachers RENAME TO staff;              -- rename a table

-- Change a type (not supported by SQLite)
ALTER TABLE teachers ALTER COLUMN phone TYPE VARCHAR(20);   -- PostgreSQL
ALTER TABLE teachers MODIFY phone VARCHAR(20);              -- MySQL
```

### 3.6 Removing tables

```sql
DROP TABLE marks;                 -- removes the table and its data
DROP TABLE IF EXISTS marks;       -- no error if it is missing
TRUNCATE TABLE marks;             -- keeps the table, removes all rows (SQLite: DELETE FROM marks;)
```

Drop child tables (those with foreign keys, like `marks`) before parent tables (`students`), or the database will refuse.

## 4. Inserting, updating and deleting data (DML)

`INSERT` adds rows, `UPDATE` changes them and `DELETE` removes them. Run the sample data below once; every later section uses it.

### 4.1 INSERT

```sql
-- One row, naming the columns (best practice)
INSERT INTO classes (class_id, class_name, grade)
VALUES (1, 'Grade 7 East', 7);

-- Several rows at once
INSERT INTO classes (class_id, class_name, grade) VALUES
  (2, 'Grade 8 East', 8),
  (3, 'Grade 9 East', 9),
  (4, 'Grade 9 West', 9);
```

Text and dates go in **single quotes**. A name with an apostrophe doubles it: `'O''Brien'`.

### 4.2 Sample data for the `shule` database

```sql
INSERT INTO teachers VALUES
  (1, 'TSC1001', 'Mary',   'Achieng', '0712000001', '2015-01-10'),
  (2, 'TSC1002', 'Peter',  'Mwangi',  '0722000002', '2018-05-02'),
  (3, 'TSC1003', 'Fatuma', 'Hassan',  NULL,         '2020-09-01'),
  (4, 'TSC1004', 'John',   'Kiprop',  '0733000004', '2022-01-04');

INSERT INTO students VALUES
  (1, 'ADM001', 'Amani',   'Otieno',    'M', '2012-04-15', 3,    0),
  (2, 'ADM002', 'Wanjiru', 'Kamau',     'F', '2012-09-02', 3,    2500),
  (3, 'ADM003', 'Halima',  'Abdi',      'F', '2011-12-20', 4,    0),
  (4, 'ADM004', 'Kevin',   'Kiprotich', 'M', '2012-02-11', 4,    4000),
  (5, 'ADM005', 'Neema',   'Wafula',    'F', '2013-06-30', 2,    1200),
  (6, 'ADM006', 'Brian',   'Mutua',     'M', '2014-01-19', 1,    0),
  (7, 'ADM007', 'Faith',   'Njeri',     'F', '2012-11-05', 3,    0),
  (8, 'ADM008', 'Hassan',  'Omar',      'M', '2013-03-08', NULL, 3000);

INSERT INTO subjects VALUES
  (1, 'Mathematics', 2),
  (2, 'English', 1),
  (3, 'Integrated Science', 3),
  (4, 'Kiswahili', NULL);

INSERT INTO marks (student_id, subject_id, term, year, score) VALUES
  (1,1,1,2027,78), (1,2,1,2027,65), (1,3,1,2027,82),
  (2,1,1,2027,91), (2,2,1,2027,88), (2,3,1,2027,75),
  (3,1,1,2027,55), (3,2,1,2027,72), (3,3,1,2027,60),
  (4,1,1,2027,40), (4,2,1,2027,58),
  (7,1,1,2027,67), (7,3,1,2027,70),
  (5,1,1,2027,85);
```

This gives 4 classes, 4 teachers, 8 students, 4 subjects and 14 marks. Hassan (student 8) has no class yet and Kiswahili has no teacher; later sections use these gaps.

### 4.3 Copying rows with INSERT ... SELECT

```sql
CREATE TABLE fee_defaulters (student_id INTEGER, balance NUMERIC(10,2));

INSERT INTO fee_defaulters (student_id, balance)
SELECT student_id, fees_balance FROM students WHERE fees_balance > 0;
```

### 4.4 UPDATE

```sql
-- Wanjiru paid 1,000 shillings
UPDATE students
SET fees_balance = fees_balance - 1000
WHERE student_id = 2;

-- Change several columns at once
UPDATE teachers
SET phone = '0700111222', hired_on = '2020-09-02'
WHERE teacher_id = 3;
```

**Always write the WHERE clause.** `UPDATE students SET fees_balance = 0;` without `WHERE` clears every learner’s balance. Test the same WHERE with a SELECT first.

### 4.5 DELETE

```sql
DELETE FROM marks WHERE student_id = 4 AND subject_id = 2;
DELETE FROM fee_defaulters;      -- removes all rows: no WHERE
```

A row that other rows point to (a student with marks) cannot be deleted while the foreign key exists. Options in the table definition:

- `REFERENCES students(student_id) ON DELETE CASCADE`: deleting the student also deletes their marks.
- `ON DELETE SET NULL`: the child keeps the row but the link becomes NULL.
- `ON DELETE RESTRICT` (the default behaviour): the delete is refused.

### 4.6 Seeing what changed: RETURNING

PostgreSQL and SQLite (3.35 or newer) can return the changed rows:

```sql
UPDATE students SET fees_balance = 0 WHERE student_id = 5
RETURNING student_id, first_name, fees_balance;
```

### 4.7 Insert or update (upsert)

Used when a row may already exist, such as re-entering a mark.

```sql
-- PostgreSQL and SQLite
INSERT INTO marks (student_id, subject_id, term, year, score)
VALUES (1, 1, 1, 2027, 80)
ON CONFLICT (student_id, subject_id, term, year)
DO UPDATE SET score = excluded.score;

-- MySQL
INSERT INTO marks (student_id, subject_id, term, year, score)
VALUES (1, 1, 1, 2027, 80)
ON DUPLICATE KEY UPDATE score = VALUES(score);
```

If you ran this upsert, set Amani’s Mathematics mark back to 78 so later answers match: `UPDATE marks SET score = 78 WHERE student_id = 1 AND subject_id = 1;`

## 5. Querying basics: SELECT

`SELECT` reads data without changing it. The results shown in sections 5 to 8 assume the sample data from 4.2 exactly as loaded; if you tried the UPDATE and DELETE examples in 4.3 to 4.7, drop the tables and run 3.4 and 4.2 again.

### 5.1 Choosing columns

```sql
SELECT * FROM students;                          -- all columns (fine for exploring)
SELECT first_name, last_name FROM students;      -- only what you need (better)
SELECT first_name AS name, fees_balance AS balance FROM students;   -- AS renames output
SELECT first_name || ' ' || last_name AS full_name FROM students;   -- join text (SQLite, PostgreSQL)
SELECT CONCAT(first_name, ' ', last_name) AS full_name FROM students; -- MySQL (also PostgreSQL)
SELECT score, score * 0.7 AS weighted FROM marks;                   -- calculations
```

### 5.2 Filtering rows: WHERE

```sql
SELECT first_name, last_name FROM students WHERE gender = 'F';
```

Result: Wanjiru Kamau, Halima Abdi, Neema Wafula, Faith Njeri (4 rows).

| Operator | Meaning | Example |
| --- | --- | --- |
| = | equal | `grade = 9` |
| <> or != | not equal | `gender <> 'M'` |
| > < >= <= | comparison | `score >= 50` |
| AND | both true | `class_id = 3 AND gender = 'F'` |
| OR | either true | `class_id = 3 OR class_id = 4` |
| NOT | reverses | `NOT gender = 'M'` |
| BETWEEN a AND b | inclusive range | `score BETWEEN 60 AND 80` |
| IN (...) | in a list | `class_id IN (3, 4)` |
| LIKE | text pattern | `last_name LIKE 'K%'` |
| IS NULL / IS NOT NULL | missing value | `class_id IS NULL` |

```sql
SELECT * FROM marks WHERE score BETWEEN 60 AND 80;            -- 7 rows
SELECT first_name FROM students WHERE class_id IN (3, 4);     -- Amani, Wanjiru, Halima, Kevin, Faith
SELECT last_name FROM students WHERE last_name LIKE 'K%';     -- Kamau, Kiprotich
```

`LIKE` wildcards: `%` means any number of characters and `_` means exactly one. `'_a%'` matches names whose second letter is *a*. In PostgreSQL `LIKE` is case-sensitive; use `ILIKE` to ignore case.

Use brackets when mixing AND and OR, because AND is evaluated first:

```sql
SELECT * FROM students
WHERE (class_id = 3 OR class_id = 4) AND gender = 'F';   -- Wanjiru, Halima, Faith
```

### 5.3 NULL: the missing value

NULL means *unknown* or *not entered*. It is not zero and not an empty string.

```sql
SELECT first_name FROM students WHERE class_id IS NULL;   -- Hassan
SELECT first_name FROM students WHERE class_id = NULL;    -- WRONG: always returns nothing
```

Any calculation with NULL gives NULL (`5 + NULL` is NULL). `COALESCE` replaces NULL with a value you choose:

```sql
SELECT first_name, COALESCE(phone, 'no phone') AS phone FROM teachers;
```

### 5.4 Sorting: ORDER BY

```sql
SELECT first_name, date_of_birth FROM students ORDER BY date_of_birth;        -- oldest first (ASC is default)
SELECT first_name, fees_balance FROM students ORDER BY fees_balance DESC;     -- largest balance first
SELECT * FROM students ORDER BY class_id, last_name;                          -- by class, then surname
```

The oldest learner is Halima (born 2011-12-20); the youngest is Brian (2014-01-19).

### 5.5 Limiting rows

```sql
-- Top 3 fee balances (SQLite, MySQL, PostgreSQL)
SELECT first_name, fees_balance FROM students
ORDER BY fees_balance DESC
LIMIT 3;                      -- Kevin 4000, Hassan 3000, Wanjiru 2500

SELECT * FROM students ORDER BY student_id LIMIT 3 OFFSET 3;   -- rows 4 to 6 (paging)

-- Standard SQL form, also in PostgreSQL:  FETCH FIRST 3 ROWS ONLY
-- SQL Server:  SELECT TOP 3 ...
```

### 5.6 Removing duplicates: DISTINCT

```sql
SELECT DISTINCT class_id FROM students;    -- 1, 2, 3, 4 and NULL: 5 rows
SELECT DISTINCT gender, class_id FROM students;   -- unique pairs
```

### 5.7 The order SQL runs a query

You write `SELECT ... FROM ... WHERE ... GROUP BY ... HAVING ... ORDER BY ... LIMIT`, but the database works in this order:

1. FROM (and JOINs): which tables
2. WHERE: which rows
3. GROUP BY: make groups
4. HAVING: which groups
5. SELECT: which columns and calculations
6. DISTINCT
7. ORDER BY
8. LIMIT / OFFSET

This explains why a column alias made in SELECT cannot be used in WHERE, but can be used in ORDER BY.

## 6. Functions, aggregation, GROUP BY and CASE

Aggregate functions turn many rows into one value; `GROUP BY` produces one value per group, such as one average per subject.

### 6.1 Aggregate functions

| Function | Returns | On the sample data |
| --- | --- | --- |
| COUNT(\*) | number of rows | `SELECT COUNT(*) FROM students;` gives 8 |
| COUNT(column) | rows where the column is not NULL | `COUNT(class_id)` gives 7 |
| COUNT(DISTINCT column) | number of different values | `COUNT(DISTINCT class_id)` gives 4 |
| SUM(column) | total | `SUM(fees_balance)` gives 10700 |
| AVG(column) | mean | `AVG(score)` from marks gives 70.43 |
| MAX / MIN | largest / smallest | `MAX(score)` 91, `MIN(score)` 40 |

All aggregates except `COUNT(*)` ignore NULL values.

### 6.2 GROUP BY

```sql
SELECT subject_id,
       COUNT(*)             AS entries,
       ROUND(AVG(score), 2) AS mean_score,
       MAX(score)           AS top_score
FROM marks
GROUP BY subject_id;
```

| subject\_id | entries | mean\_score | top\_score |
| --- | --- | --- | --- |
| 1 | 6 | 69.33 | 91 |
| 2 | 4 | 70.75 | 88 |
| 3 | 4 | 71.75 | 82 |

Rule: every column in SELECT must either be inside an aggregate or listed in GROUP BY. PostgreSQL enforces this; older MySQL settings may silently return a random value instead.

```sql
-- Number of learners in each class
SELECT class_id, COUNT(*) AS learners
FROM students
GROUP BY class_id
ORDER BY learners DESC;     -- class 3 has 3, class 4 has 2, the rest 1 each (including NULL)
```

### 6.3 HAVING: filtering groups

`WHERE` filters rows before grouping; `HAVING` filters groups after grouping.

```sql
-- Learners whose average is 70 or more
SELECT student_id, ROUND(AVG(score), 2) AS average
FROM marks
GROUP BY student_id
HAVING AVG(score) >= 70
ORDER BY average DESC;
```

Result: student 5 (85.00), student 2 (84.67), student 1 (75.00).

### 6.4 Number functions

```sql
SELECT ROUND(70.428, 1);   -- 70.4
SELECT CEIL(70.1);         -- 71   (CEILING in SQL Server)
SELECT FLOOR(70.9);        -- 70
SELECT ABS(-5);            -- 5
SELECT 17 % 5;             -- 2    (remainder; MOD(17,5) in some databases)
```

Dividing two integers gives an integer in SQLite and PostgreSQL: `7 / 2` is 3. Write `7.0 / 2` or `CAST(7 AS REAL) / 2` to get 3.5.

### 6.5 Text functions

```sql
SELECT UPPER(last_name), LOWER(first_name) FROM students;
SELECT LENGTH(first_name) FROM students;          -- MySQL: CHAR_LENGTH counts letters
SELECT SUBSTR(adm_no, 4, 3) FROM students;        -- 'ADM001' gives '001' (SUBSTRING also works)
SELECT TRIM('  Nakuru  ');                        -- 'Nakuru'
SELECT REPLACE(phone, '07', '+2547') FROM teachers;
```

### 6.6 Date functions (these differ most between databases)

| Task | SQLite | MySQL | PostgreSQL |
| --- | --- | --- | --- |
| Today’s date | `DATE('now')` | `CURDATE()` | `CURRENT_DATE` |
| Year of a date | `STRFTIME('%Y', d)` | `YEAR(d)` | `EXTRACT(YEAR FROM d)` |
| Add 30 days | `DATE(d, '+30 days')` | `DATE_ADD(d, INTERVAL 30 DAY)` | `d + INTERVAL '30 days'` |
| Age in years | `(STRFTIME('%Y','now') - STRFTIME('%Y', d))` (approximate) | `TIMESTAMPDIFF(YEAR, d, CURDATE())` | `DATE_PART('year', AGE(d))` |

```sql
-- Learners born in 2012 (PostgreSQL)
SELECT first_name FROM students WHERE EXTRACT(YEAR FROM date_of_birth) = 2012;
-- Amani, Wanjiru, Kevin, Faith
```

### 6.7 CASE: if-then logic

```sql
SELECT student_id, subject_id, score,
       CASE
           WHEN score >= 80 THEN 'A'
           WHEN score >= 65 THEN 'B'
           WHEN score >= 50 THEN 'C'
           ELSE 'D'
       END AS grade
FROM marks;
```

The first true condition wins, so order the tests from highest to lowest. This grading scale is only an example; use your school’s own scale.

CASE inside an aggregate counts by category:

```sql
SELECT COUNT(CASE WHEN gender = 'F' THEN 1 END) AS girls,
       COUNT(CASE WHEN gender = 'M' THEN 1 END) AS boys
FROM students;          -- girls 4, boys 4
```

### 6.8 Converting types: CAST

```sql
SELECT CAST('2027' AS INTEGER) + 1;     -- 2028
SELECT CAST(score AS INTEGER) FROM marks;
-- PostgreSQL shorthand: score::INTEGER
```

## 7. Joins

A join combines rows from two or more tables using a matching column, usually a foreign key matched to a primary key.

### 7.1 Join types at a glance

| Join | Keeps | Sample result: students joined to classes |
| --- | --- | --- |
| INNER JOIN | only rows that match in both tables | 7 rows (Hassan has no class, so he is left out) |
| LEFT JOIN | every row from the left table, plus matches | 8 rows; Hassan’s class columns are NULL |
| RIGHT JOIN | every row from the right table, plus matches | all classes, with their students |
| FULL OUTER JOIN | every row from both tables | all students and all classes |
| CROSS JOIN | every row paired with every row | 8 x 4 = 32 rows |

Support: MySQL has no FULL OUTER JOIN (combine a LEFT and a RIGHT JOIN with UNION). SQLite supports RIGHT and FULL from version 3.39.

### 7.2 INNER JOIN

```sql
SELECT s.first_name, s.last_name, c.class_name
FROM students AS s
INNER JOIN classes AS c ON s.class_id = c.class_id
ORDER BY c.class_name;
```

`s` and `c` are **table aliases**; they save typing and are required when two tables have a column with the same name. `JOIN` on its own means `INNER JOIN`.

### 7.3 LEFT JOIN

```sql
SELECT s.first_name, c.class_name
FROM students s
LEFT JOIN classes c ON s.class_id = c.class_id;
```

Hassan appears with `class_name` NULL. LEFT JOIN is the tool for finding **missing** things:

```sql
-- Learners with no marks entered
SELECT s.first_name
FROM students s
LEFT JOIN marks m ON s.student_id = m.student_id
WHERE m.mark_id IS NULL;          -- Brian, Hassan

-- Subjects with no teacher
SELECT sub.subject_name
FROM subjects sub
LEFT JOIN teachers t ON sub.teacher_id = t.teacher_id
WHERE t.teacher_id IS NULL;       -- Kiswahili
```

### 7.4 Joining three or more tables: a report card

```sql
SELECT s.first_name, sub.subject_name, m.score,
       t.first_name || ' ' || t.last_name AS teacher
FROM marks m
JOIN students s   ON m.student_id = s.student_id
JOIN subjects sub ON m.subject_id = sub.subject_id
LEFT JOIN teachers t ON sub.teacher_id = t.teacher_id
WHERE s.adm_no = 'ADM001' AND m.term = 1 AND m.year = 2027;
```

| first\_name | subject\_name | score | teacher |
| --- | --- | --- | --- |
| Amani | Mathematics | 78 | Peter Mwangi |
| Amani | English | 65 | Mary Achieng |
| Amani | Integrated Science | 82 | Fatuma Hassan |

In MySQL, write `CONCAT(t.first_name, ' ', t.last_name)` instead of `||`.

### 7.5 Joins with grouping: class averages

```sql
SELECT c.class_name, ROUND(AVG(m.score), 2) AS class_mean, COUNT(DISTINCT s.student_id) AS learners
FROM classes c
JOIN students s ON s.class_id = c.class_id
JOIN marks m    ON m.student_id = s.student_id
GROUP BY c.class_name
ORDER BY class_mean DESC;
```

| class\_name | class\_mean | learners |
| --- | --- | --- |
| Grade 8 East | 85.00 | 1 |
| Grade 9 East | 77.00 | 3 |
| Grade 9 West | 57.00 | 2 |

Grade 9 East: (225 + 254 + 137) / 8 marks = 77.00. Grade 9 West: (187 + 98) / 5 marks = 57.00. Brian’s class (Grade 7 East) disappears because he has no marks; use LEFT JOIN to keep it.

### 7.6 Self join

A table joined to itself. Example: pairs of learners in the same class.

```sql
SELECT a.first_name AS learner, b.first_name AS classmate
FROM students a
JOIN students b ON a.class_id = b.class_id AND a.student_id < b.student_id;
```

The condition `a.student_id < b.student_id` stops a learner pairing with themself and removes duplicate pairs.

### 7.7 CROSS JOIN

```sql
-- Every student paired with every subject: a template for entering marks
SELECT s.first_name, sub.subject_name
FROM students s CROSS JOIN subjects sub;      -- 8 x 4 = 32 rows
```

A join written without an `ON` condition becomes a cross join by accident and produces huge results. Always check your ON clauses.

## 8. Subqueries, CTEs and set operations

A subquery is a query inside another query; a CTE (common table expression) is a named subquery written first, which makes long queries readable.

### 8.1 Subquery returning one value

```sql
-- Marks above the overall average (70.43)
SELECT student_id, subject_id, score
FROM marks
WHERE score > (SELECT AVG(score) FROM marks);      -- 7 rows: 78, 82, 91, 88, 75, 72, 85
```

### 8.2 Subquery returning a list: IN and NOT IN

```sql
-- Learners in Grade 9 classes
SELECT first_name FROM students
WHERE class_id IN (SELECT class_id FROM classes WHERE grade = 9);
-- Amani, Wanjiru, Halima, Kevin, Faith
```

Be careful with `NOT IN` when the subquery can return NULL: the whole condition becomes unknown and returns no rows. Use `NOT EXISTS` instead.

### 8.3 EXISTS and NOT EXISTS

```sql
-- Learners who have at least one mark below 50
SELECT s.first_name FROM students s
WHERE EXISTS (SELECT 1 FROM marks m WHERE m.student_id = s.student_id AND m.score < 50);
-- Kevin

-- Learners with no marks
SELECT s.first_name FROM students s
WHERE NOT EXISTS (SELECT 1 FROM marks m WHERE m.student_id = s.student_id);
-- Brian, Hassan
```

### 8.4 Correlated subquery

The inner query uses a value from the outer row, so it runs once per row.

```sql
-- Each learner's best score
SELECT s.first_name,
       (SELECT MAX(m.score) FROM marks m WHERE m.student_id = s.student_id) AS best
FROM students s;          -- Brian and Hassan show NULL
```

### 8.5 Subquery in FROM (derived table)

```sql
SELECT AVG(student_avg) AS mean_of_means
FROM (SELECT student_id, AVG(score) AS student_avg
      FROM marks GROUP BY student_id) AS t;
```

### 8.6 Common table expressions: WITH

The same idea, written top-down:

```sql
WITH student_avg AS (
    SELECT student_id, AVG(score) AS avg_score
    FROM marks
    GROUP BY student_id
),
top_learners AS (
    SELECT student_id FROM student_avg WHERE avg_score >= 70
)
SELECT s.first_name, s.last_name
FROM students s
JOIN top_learners t ON s.student_id = t.student_id;     -- Amani, Wanjiru, Neema
```

CTEs work in SQLite, PostgreSQL and MySQL 8.0 or newer.

### 8.7 Recursive CTE

A CTE that refers to itself, used for sequences and hierarchies (such as staff reporting lines).

```sql
-- Numbers 1 to 10
WITH RECURSIVE n(x) AS (
    SELECT 1
    UNION ALL
    SELECT x + 1 FROM n WHERE x < 10
)
SELECT x FROM n;
```

### 8.8 Set operations

They combine the results of two SELECTs that have the same number and types of columns.

| Operator | Result |
| --- | --- |
| UNION | rows from both, duplicates removed |
| UNION ALL | rows from both, duplicates kept (faster) |
| INTERSECT | rows in both |
| EXCEPT (MINUS in Oracle) | rows in the first but not the second |

```sql
-- One list of names: teachers and learners
SELECT first_name, phone FROM teachers
UNION
SELECT first_name, NULL FROM students;

-- Learners who sat Mathematics but not English
SELECT student_id FROM marks WHERE subject_id = 1
EXCEPT
SELECT student_id FROM marks WHERE subject_id = 2;     -- students 5 and 7
```

MySQL supports INTERSECT and EXCEPT from version 8.0.31.

## 9. Database design: keys, relationships and normalisation

Good design stores each fact once, in the right table, so data stays correct when it changes.

### 9.1 Keys

| Key | Meaning | Example in `shule` |
| --- | --- | --- |
| Primary key | Column(s) that uniquely identify a row | `students.student_id` |
| Candidate key | Any column that could be the primary key | `students.adm_no` (also unique) |
| Surrogate key | A made-up number with no meaning outside the database | `student_id` 1, 2, 3 |
| Natural key | A real-world identifier | `adm_no`, `tsc_number` |
| Composite key | A key made of two or more columns | (`student_id`, `subject_id`, `term`, `year`) in `marks` |
| Foreign key | Column that points to a primary key in another table | `students.class_id` points to `classes.class_id` |

Prefer surrogate primary keys and keep natural identifiers as UNIQUE columns: admission numbers sometimes change, ID numbers never should.

### 9.2 Relationships

| Type | Meaning | Example | How it is built |
| --- | --- | --- | --- |
| One-to-one (1:1) | one row matches at most one row | a teacher and their staff-house record | foreign key with UNIQUE |
| One-to-many (1:M) | one row matches many rows | one class has many students | foreign key on the “many” side (`students.class_id`) |
| Many-to-many (M:N) | many rows match many rows | students and subjects | a **junction table** (`marks`) holding both foreign keys |

### 9.3 The `shule` entity-relationship diagram

*Diagram: Marks joins students to subjects; each line is a foreign key (shule database · 5 tables, 4 relationships)*

+ classes · class\_id (PK) · class\_name · grade
+ teachers
  + teacher\_id (PK)
  + tsc\_number
  + first\_name
  + last\_name
  + phone
  + hired\_on
+ students
  + student\_id (PK)
  + adm\_no
  + first\_name
  + last\_name
  + gender
  + date\_of\_birth
  + class\_id (FK)
  + fees\_balance
+ subjects · subject\_id (PK) · subject\_name · teacher\_id (FK)
+ marks (junction table)
  + mark\_id (PK)
  + student\_id (FK)
  + subject\_id (FK)
  + term
  + year
  + score
+ PK = primary key, FK = foreign key. Each line runs from a parent table (1) to a child table (many).
+ classes — students: 1 · many
+ teachers — subjects: 1 · many
+ students — marks (junction table): 1 · many
+ marks (junction table) — subjects: 1 · many

One class has many students and one teacher has many subjects. Students and subjects are many-to-many, so the `marks` table sits between them and holds a foreign key to each.

### 9.4 Normalisation

Normalisation splits data into tables to remove repetition. Each normal form adds a rule.

**Unnormalised table** (bad):

| adm\_no | name | class | class\_teacher | subjects |
| --- | --- | --- | --- | --- |
| ADM001 | Amani Otieno | Grade 9 East | Mary Achieng | Maths, English, Science |
| ADM002 | Wanjiru Kamau | Grade 9 East | Mary Achieng | Maths, English |

Problems: several values in one cell, the class teacher repeated on every row, and renaming a class means editing many rows (an *update anomaly*).

**First normal form (1NF)**: each cell holds one value and each row is unique. Split *subjects* so each subject is its own row.

**Second normal form (2NF)**: 1NF, and every non-key column depends on the **whole** key. In a table keyed on (adm\_no, subject), the learner’s name depends only on adm\_no, so names move to a `students` table.

**Third normal form (3NF)**: 2NF, and no non-key column depends on another non-key column. *class\_teacher* depends on *class*, not on the learner, so it moves to a `classes` table.

The `shule` schema in section 3 is already in 3NF.

### 9.5 When to denormalise

Reports that read millions of rows sometimes store a copy of a total (such as a learner’s term mean) to avoid recalculating it. Do this only when a measured query is too slow, and keep the copy updated with a trigger (section 13).

### 9.6 Naming rules

- Table names: plural nouns, lower case, words joined by underscores (`fee_payments`).
- Column names: singular and clear (`date_of_birth`, not `dob1`).
- Foreign keys: name them after the table they point to (`class_id`).
- Avoid spaces and reserved words such as `order`, `group` and `user` as names.

## 10. Views and indexes

A view is a saved query that behaves like a table; an index is a lookup structure that makes searching a column fast.

### 10.1 Views

```sql
CREATE VIEW report_cards AS
SELECT s.adm_no, s.first_name, s.last_name, c.class_name,
       sub.subject_name, m.term, m.year, m.score
FROM marks m
JOIN students s   ON m.student_id = s.student_id
JOIN subjects sub ON m.subject_id = sub.subject_id
LEFT JOIN classes c ON s.class_id = c.class_id;

-- Use it like a table
SELECT * FROM report_cards WHERE class_name = 'Grade 9 West';
```

Why use views:

- **Simplicity**: hide long joins behind one name.
- **Security**: give a user access to the view but not the underlying tables (for example, hide `fees_balance` from subject teachers).
- **Consistency**: everyone uses the same calculation of, say, the class mean.

```sql
DROP VIEW report_cards;
CREATE OR REPLACE VIEW ...      -- MySQL and PostgreSQL: change an existing view
```

A normal view stores no data; it reruns its query each time. PostgreSQL also has **materialised views**, which store the result and must be refreshed:

```sql
CREATE MATERIALIZED VIEW class_means AS
SELECT s.class_id, AVG(m.score) AS mean
FROM marks m JOIN students s ON m.student_id = s.student_id
GROUP BY s.class_id;

REFRESH MATERIALIZED VIEW class_means;
```

### 10.2 Indexes

Without an index, the database reads every row to find a match (a *full table scan*). An index works like the index at the back of a textbook: it jumps straight to the right rows.

```sql
CREATE INDEX idx_students_last_name ON students (last_name);
CREATE INDEX idx_marks_student_term ON marks (student_id, term, year);   -- composite index
CREATE UNIQUE INDEX idx_teachers_tsc ON teachers (tsc_number);

DROP INDEX idx_students_last_name;                 -- SQLite, PostgreSQL
DROP INDEX idx_students_last_name ON students;     -- MySQL
```

Primary keys and UNIQUE columns get an index automatically.

### 10.3 When to add an index

| Add an index on | Avoid indexing |
| --- | --- |
| Foreign key columns used in JOINs (`marks.student_id`) | Small tables (a few hundred rows) |
| Columns often in WHERE (`adm_no`, `last_name`) | Columns with few distinct values (`gender`) |
| Columns used in ORDER BY on large tables | Tables that are written to far more than they are read |

Each index speeds up reads but slows down INSERT, UPDATE and DELETE, and uses disk space.

### 10.4 Composite index order

An index on `(student_id, term, year)` helps queries that filter on `student_id`, or `student_id` and `term`, or all three. It does **not** help a query that filters only on `term`, because the index is sorted by `student_id` first, like a phone book sorted by surname cannot find everyone called John.

### 10.5 Things that stop an index being used

- Wrapping the column in a function: `WHERE UPPER(last_name) = 'KAMAU'` (fix: an expression index, or store the data in a consistent case).
- A leading wildcard: `WHERE last_name LIKE '%mau'`.
- Comparing different types: `WHERE adm_no = 1` when `adm_no` is text.

Section 15 shows how to check whether an index is used with `EXPLAIN`.

## 11. Transactions and ACID

A transaction groups several statements so they all succeed together or all fail together; nothing is ever half done.

### 11.1 Example: recording a fee payment

A payment must reduce the balance **and** be recorded in a payments table. If the second step fails, the first must be undone.

```sql
CREATE TABLE fee_payments (
    payment_id  INTEGER PRIMARY KEY,
    student_id  INTEGER REFERENCES students(student_id),
    amount      NUMERIC(10,2) CHECK (amount > 0),
    paid_on     DATE,
    mpesa_code  VARCHAR(12) UNIQUE
);

BEGIN;                                           -- START TRANSACTION in MySQL also works
UPDATE students SET fees_balance = fees_balance - 1500 WHERE student_id = 4;
INSERT INTO fee_payments (student_id, amount, paid_on, mpesa_code)
VALUES (4, 1500, '2027-01-12', 'SAB12CD34E');
COMMIT;                                          -- make both changes permanent
```

If something goes wrong before COMMIT:

```sql
ROLLBACK;        -- undo everything since BEGIN
```

### 11.2 Savepoints

```sql
BEGIN;
UPDATE students SET class_id = 4 WHERE student_id = 8;
SAVEPOINT after_class;
UPDATE students SET fees_balance = 0 WHERE student_id = 8;   -- a mistake
ROLLBACK TO SAVEPOINT after_class;                           -- undo only the mistake
COMMIT;                                                      -- the class change is kept
```

### 11.3 ACID properties

| Property | Meaning | In the fee example |
| --- | --- | --- |
| Atomicity | All or nothing | Balance and payment record change together |
| Consistency | Data always obeys the rules (constraints) | A negative payment is refused by CHECK |
| Isolation | Transactions running at the same time do not disturb each other | Two clerks entering payments for the same learner do not overwrite each other |
| Durability | Once committed, the change survives a power cut | The payment is still there after a restart |

### 11.4 Autocommit

By default, each statement typed on its own is a transaction that commits immediately. After `BEGIN`, nothing is permanent until `COMMIT`. In MySQL, `SET autocommit = 0;` turns this off for the session.

### 11.5 Concurrency problems and isolation levels

| Problem | What happens |
| --- | --- |
| Dirty read | Reading another transaction’s changes before it commits |
| Non-repeatable read | Reading the same row twice and getting different values |
| Phantom read | Running the same query twice and getting new rows |
| Lost update | Two transactions read the same balance, both subtract, one change is lost |

| Isolation level | Prevents | Default in |
| --- | --- | --- |
| READ UNCOMMITTED | nothing | (rarely used) |
| READ COMMITTED | dirty reads | PostgreSQL, SQL Server |
| REPEATABLE READ | dirty and non-repeatable reads | MySQL (InnoDB) |
| SERIALIZABLE | all of the above | SQLite (effectively) |

```sql
SET TRANSACTION ISOLATION LEVEL SERIALIZABLE;   -- run right after BEGIN (PostgreSQL)
```

### 11.6 Avoiding lost updates

Let the database do the arithmetic (`SET fees_balance = fees_balance - 1500`) instead of reading the balance into a program, subtracting, and writing it back. Where you must read first, lock the row:

```sql
BEGIN;
SELECT fees_balance FROM students WHERE student_id = 4 FOR UPDATE;   -- MySQL, PostgreSQL
-- other transactions wait here until COMMIT
UPDATE students SET fees_balance = 2500 WHERE student_id = 4;
COMMIT;
```

### 11.7 Deadlocks

A deadlock happens when transaction A waits for a row locked by B while B waits for a row locked by A. The database stops one of them with an error. Prevent it by always updating tables and rows in the same order, and by keeping transactions short.

## 12. Window functions and advanced queries

A window function calculates across a set of related rows but, unlike GROUP BY, keeps every row in the result. This is how you rank learners and calculate class positions. Supported in PostgreSQL, MySQL 8.0 or newer and SQLite 3.25 or newer.

### 12.1 The pattern

```sql
function() OVER (PARTITION BY column ORDER BY column)
```

- `PARTITION BY` splits the rows into groups (like GROUP BY, but rows are not merged).
- `ORDER BY` sets the order inside each group.

### 12.2 Ranking: position in Mathematics

```sql
SELECT s.first_name, m.score,
       RANK() OVER (ORDER BY m.score DESC) AS position
FROM marks m
JOIN students s ON s.student_id = m.student_id
WHERE m.subject_id = 1;
```

| first\_name | score | position |
| --- | --- | --- |
| Wanjiru | 91 | 1 |
| Neema | 85 | 2 |
| Amani | 78 | 3 |
| Faith | 67 | 4 |
| Halima | 55 | 5 |
| Kevin | 40 | 6 |

### 12.3 ROW\_NUMBER, RANK and DENSE\_RANK with ties

For scores 90, 85, 85, 70:

| score | ROW\_NUMBER | RANK | DENSE\_RANK |
| --- | --- | --- | --- |
| 90 | 1 | 1 | 1 |
| 85 | 2 | 2 | 2 |
| 85 | 3 | 2 | 2 |
| 70 | 4 | 4 | 3 |

Schools usually use `RANK`: two learners tie for 2nd and the next is 4th.

### 12.4 Class positions with PARTITION BY

```sql
WITH averages AS (
    SELECT s.student_id, s.first_name, s.class_id, AVG(m.score) AS mean
    FROM students s JOIN marks m ON m.student_id = s.student_id
    GROUP BY s.student_id, s.first_name, s.class_id
)
SELECT class_id, first_name, ROUND(mean, 2) AS mean,
       RANK() OVER (PARTITION BY class_id ORDER BY mean DESC) AS class_position
FROM averages
ORDER BY class_id, class_position;
```

| class\_id | first\_name | mean | class\_position |
| --- | --- | --- | --- |
| 2 | Neema | 85.00 | 1 |
| 3 | Wanjiru | 84.67 | 1 |
| 3 | Amani | 75.00 | 2 |
| 3 | Faith | 68.50 | 3 |
| 4 | Halima | 62.33 | 1 |
| 4 | Kevin | 49.00 | 2 |

### 12.5 Aggregates as windows: running totals and comparisons

```sql
-- Running total of fee balances
SELECT student_id, fees_balance,
       SUM(fees_balance) OVER (ORDER BY student_id) AS running_total
FROM students;          -- ends at 10700

-- Each mark compared with the subject mean
SELECT student_id, subject_id, score,
       ROUND(AVG(score) OVER (PARTITION BY subject_id), 2) AS subject_mean,
       score - AVG(score) OVER (PARTITION BY subject_id)   AS above_mean
FROM marks;
```

### 12.6 LAG and LEAD: comparing with the previous or next row

```sql
-- Change in a learner's Mathematics score from term to term
SELECT student_id, year, term, score,
       score - LAG(score) OVER (PARTITION BY student_id ORDER BY year, term) AS change
FROM marks
WHERE subject_id = 1;
```

The first term shows NULL because there is no earlier row. With only Term 1 data loaded, every change is NULL; add Term 2 marks to see it work.

### 12.7 Other window functions

| Function | Use |
| --- | --- |
| NTILE(4) | splits rows into 4 equal bands (quartiles) |
| FIRST\_VALUE(x) / LAST\_VALUE(x) | first or last value in the window |
| PERCENT\_RANK() | relative position from 0 to 1 |
| AVG(x) OVER (ORDER BY d ROWS BETWEEN 2 PRECEDING AND CURRENT ROW) | 3-row moving average |

### 12.8 Turning rows into columns (pivot)

```sql
SELECT s.first_name,
       MAX(CASE WHEN m.subject_id = 1 THEN m.score END) AS maths,
       MAX(CASE WHEN m.subject_id = 2 THEN m.score END) AS english,
       MAX(CASE WHEN m.subject_id = 3 THEN m.score END) AS science
FROM students s
LEFT JOIN marks m ON m.student_id = s.student_id
GROUP BY s.student_id, s.first_name;
```

This produces a mark sheet with one row per learner; Amani’s row reads 78, 65, 82.

### 12.9 Working with JSON

Modern databases can store and query JSON, useful for flexible data such as a learner’s extra details.

```sql
-- PostgreSQL
ALTER TABLE students ADD COLUMN extra JSONB;
UPDATE students SET extra = '{"club": "Scouts", "house": "Kilimanjaro"}' WHERE student_id = 1;
SELECT first_name, extra->>'club' AS club FROM students WHERE extra->>'house' = 'Kilimanjaro';

-- MySQL: column type JSON, read with extra->>'$.club'
-- SQLite: JSON_EXTRACT(extra, '$.club')
```

## 13. Stored procedures, functions and triggers

These are programs stored inside the database. Procedures carry out tasks, functions return a value, and triggers run automatically when data changes. Syntax differs a lot between databases; MySQL and PostgreSQL are shown. SQLite has triggers but no stored procedures.

### 13.1 Stored procedure: record a fee payment

**MySQL**

```sql
DELIMITER //
CREATE PROCEDURE record_payment(IN p_student INT, IN p_amount DECIMAL(10,2), IN p_code VARCHAR(12))
BEGIN
    START TRANSACTION;
    UPDATE students SET fees_balance = fees_balance - p_amount
    WHERE student_id = p_student;
    INSERT INTO fee_payments (student_id, amount, paid_on, mpesa_code)
    VALUES (p_student, p_amount, CURDATE(), p_code);
    COMMIT;
END //
DELIMITER ;

CALL record_payment(4, 500, 'SAB99XY12Z');
```

`DELIMITER //` tells the MySQL client that the procedure ends at `//`, so the semicolons inside it do not end it early.

**PostgreSQL**

```sql
CREATE PROCEDURE record_payment(p_student INT, p_amount NUMERIC, p_code VARCHAR)
LANGUAGE plpgsql
AS $$
BEGIN
    UPDATE students SET fees_balance = fees_balance - p_amount
    WHERE student_id = p_student;
    INSERT INTO fee_payments (student_id, amount, paid_on, mpesa_code)
    VALUES (p_student, p_amount, CURRENT_DATE, p_code);
END;
$$;

CALL record_payment(4, 500, 'SAB99XY12Z');
```

If any statement inside fails, the whole call is undone.

### 13.2 User-defined function: convert a score to a grade

**PostgreSQL**

```sql
CREATE FUNCTION grade_of(s NUMERIC) RETURNS CHAR(1)
LANGUAGE sql IMMUTABLE
AS $$
    SELECT CASE WHEN s >= 80 THEN 'A' WHEN s >= 65 THEN 'B'
                WHEN s >= 50 THEN 'C' ELSE 'D' END;
$$;
```

**MySQL**

```sql
DELIMITER //
CREATE FUNCTION grade_of(s DECIMAL(5,2)) RETURNS CHAR(1) DETERMINISTIC
BEGIN
    RETURN CASE WHEN s >= 80 THEN 'A' WHEN s >= 65 THEN 'B'
                WHEN s >= 50 THEN 'C' ELSE 'D' END;
END //
DELIMITER ;
```

Use it like any built-in function: `SELECT student_id, score, grade_of(score) FROM marks;`

### 13.3 Variables, IF and loops (PostgreSQL PL/pgSQL)

```sql
DO $$
DECLARE
    total NUMERIC;
BEGIN
    SELECT SUM(fees_balance) INTO total FROM students;
    IF total > 10000 THEN
        RAISE NOTICE 'Outstanding fees are high: %', total;
    ELSE
        RAISE NOTICE 'Outstanding fees: %', total;
    END IF;
END $$;
```

### 13.4 Triggers: an audit log of mark changes

A trigger records every change to a mark, with the old and new score and the time, so nobody can quietly alter results.

```sql
CREATE TABLE mark_audit (
    audit_id   INTEGER PRIMARY KEY,      -- PostgreSQL: add GENERATED BY DEFAULT AS IDENTITY; MySQL: INT AUTO_INCREMENT
    mark_id    INTEGER,
    old_score  NUMERIC(5,2),
    new_score  NUMERIC(5,2),
    changed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
```

**SQLite**

```sql
CREATE TRIGGER trg_mark_audit
AFTER UPDATE OF score ON marks
BEGIN
    INSERT INTO mark_audit (mark_id, old_score, new_score)
    VALUES (OLD.mark_id, OLD.score, NEW.score);
END;
```

**MySQL**

```sql
CREATE TRIGGER trg_mark_audit
AFTER UPDATE ON marks
FOR EACH ROW
INSERT INTO mark_audit (mark_id, old_score, new_score)
VALUES (OLD.mark_id, OLD.score, NEW.score);
```

**PostgreSQL** (a trigger calls a trigger function)

```sql
CREATE FUNCTION log_mark_change() RETURNS trigger
LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.score IS DISTINCT FROM OLD.score THEN
        INSERT INTO mark_audit (mark_id, old_score, new_score)
        VALUES (OLD.mark_id, OLD.score, NEW.score);
    END IF;
    RETURN NEW;
END;
$$;

CREATE TRIGGER trg_mark_audit
AFTER UPDATE ON marks
FOR EACH ROW EXECUTE FUNCTION log_mark_change();
```

Test it: `UPDATE marks SET score = 60 WHERE student_id = 3 AND subject_id = 1;` then `SELECT * FROM mark_audit;` shows old 55, new 60.

`OLD` holds the row before the change and `NEW` the row after. INSERT triggers have only NEW; DELETE triggers have only OLD.

### 13.5 BEFORE triggers: checking or fixing data

```sql
-- PostgreSQL: always store names in a consistent case
CREATE FUNCTION tidy_names() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    NEW.first_name := INITCAP(TRIM(NEW.first_name));
    NEW.last_name  := INITCAP(TRIM(NEW.last_name));
    RETURN NEW;
END; $$;

CREATE TRIGGER trg_tidy_names
BEFORE INSERT OR UPDATE ON students
FOR EACH ROW EXECUTE FUNCTION tidy_names();
```

### 13.6 Use with care

- Keep business rules in one place: either the database or the application, not scattered across both.
- Triggers are invisible to people reading application code; document them.
- Remove with `DROP PROCEDURE name;`, `DROP FUNCTION name;` and `DROP TRIGGER name;` (PostgreSQL: `DROP TRIGGER name ON marks;`).

## 14. Users, permissions and security

Give each person or program only the access it needs (the *principle of least privilege*), and never build SQL by gluing user input into a string.

### 14.1 Creating users and granting rights

**MySQL**

```sql
CREATE USER 'clerk'@'localhost' IDENTIFIED BY 'Str0ng-Passw0rd!';
GRANT SELECT, INSERT ON shule.fee_payments TO 'clerk'@'localhost';
GRANT SELECT, UPDATE (fees_balance) ON shule.students TO 'clerk'@'localhost';   -- one column only
SHOW GRANTS FOR 'clerk'@'localhost';
REVOKE INSERT ON shule.fee_payments FROM 'clerk'@'localhost';
DROP USER 'clerk'@'localhost';
```

**PostgreSQL**

```sql
CREATE ROLE clerk LOGIN PASSWORD 'Str0ng-Passw0rd!';
GRANT CONNECT ON DATABASE shule TO clerk;
GRANT SELECT, INSERT ON fee_payments TO clerk;
GRANT SELECT, UPDATE (fees_balance) ON students TO clerk;
REVOKE INSERT ON fee_payments FROM clerk;
DROP ROLE clerk;
```

SQLite has no users: anyone who can open the file can read and change everything. Protect it with file permissions.

### 14.2 Roles: permissions for a group

```sql
-- PostgreSQL (MySQL 8 has the same idea with CREATE ROLE and GRANT role TO user)
CREATE ROLE subject_teacher;
GRANT SELECT ON students, subjects TO subject_teacher;
GRANT SELECT, INSERT, UPDATE ON marks TO subject_teacher;

CREATE ROLE mwangi LOGIN PASSWORD 'Another-Str0ng-1';
GRANT subject_teacher TO mwangi;
```

Combine roles with a view (section 10) to hide sensitive columns such as `fees_balance` or phone numbers.

### 14.3 SQL injection

SQL injection happens when a program pastes user input straight into a SQL string. Suppose a login form builds:

```python
# DANGEROUS: never do this
query = "SELECT * FROM students WHERE adm_no = '" + user_input + "'"
```

If someone types `' OR '1'='1` the query becomes `... WHERE adm_no = '' OR '1'='1'`, which returns every learner. Worse input can delete tables.

**The fix: parameterised queries.** The database receives the SQL and the values separately, so input is never treated as code.

```python
# Python with sqlite3 (also psycopg for PostgreSQL, which uses %s instead of ?)
cursor.execute("SELECT * FROM students WHERE adm_no = ?", (user_input,))
```

```php
// PHP with PDO
$stmt = $pdo->prepare("SELECT * FROM students WHERE adm_no = ?");
$stmt->execute([$userInput]);
```

Django’s ORM uses parameters automatically (see the Django notes).

### 14.4 Security checklist

- Use a strong, unique password for the database superuser (`root`, `postgres`) and never use it in applications.
- Create one database user per application, with only the rights it needs.
- Do not expose port 3306 or 5432 to the internet; allow connections only from the application server.
- Store passwords for **people** (for example, a school portal’s users) as hashes, never as plain text. Use a library such as bcrypt or Argon2, or your framework’s built-in hasher.
- Keep database passwords out of code; use environment variables.
- Back up regularly and test the restore (section 16).
- Apply security updates to the database software.
- Personal data about learners is protected by Kenya’s Data Protection Act, 2019: collect only what you need and restrict who can see it.

## 15. Performance: EXPLAIN and query tuning

To make a slow query fast, first measure it with `EXPLAIN`, then fix the biggest cost, usually a missing index or reading far more rows than needed.

### 15.1 Reading a query plan

```sql
EXPLAIN SELECT * FROM students WHERE last_name = 'Kamau';            -- MySQL, PostgreSQL
EXPLAIN QUERY PLAN SELECT * FROM students WHERE last_name = 'Kamau'; -- SQLite
EXPLAIN ANALYZE SELECT * FROM students WHERE last_name = 'Kamau';    -- PostgreSQL, MySQL 8.0.18+: actually runs it and shows real times
```

| What the plan says | Meaning | Usually |
| --- | --- | --- |
| Seq Scan (PostgreSQL), type ALL (MySQL), SCAN (SQLite) | reads every row | slow on large tables |
| Index Scan / Index Seek, type ref (MySQL), SEARCH ... USING INDEX (SQLite) | jumps to matching rows using an index | fast |
| Index Only Scan, Using index (MySQL) | answers from the index without reading the table | fastest |
| Nested Loop, Hash Join, Merge Join | how two tables are joined | fine when inputs are small or indexed |
| Sort | sorting rows; may spill to disk | add an index on the ORDER BY column |
| rows / cost | the planner’s estimate of work | compare before and after a change |

On the tiny sample data the database will choose a full scan even with an index, because reading 8 rows directly is cheaper. To practise tuning, generate test data (15.4).

### 15.2 Ten habits for fast queries

1. Select only the columns you need; avoid `SELECT *` in applications.
2. Index foreign keys and the columns you filter and join on (section 10).
3. Filter early with WHERE instead of fetching everything and filtering in the program.
4. Use `LIMIT` and paging for lists shown on screen.
5. Do not wrap indexed columns in functions inside WHERE.
6. Prefer `EXISTS` to `IN` for large subqueries, and `UNION ALL` to `UNION` when duplicates are impossible.
7. Avoid the “N+1” pattern: one query for a list, then one more query per item. Use a JOIN instead.
8. Insert many rows in one statement or one transaction, not one transaction per row.
9. Keep statistics fresh: `ANALYZE;` (PostgreSQL, SQLite) or `ANALYZE TABLE marks;` (MySQL).
10. Store dates as DATE and numbers as numeric types, not text, so comparisons and indexes work properly.

### 15.3 Before and after: an example

```sql
-- Slow on a big table: function on the column blocks the index
SELECT * FROM marks WHERE CAST(year AS TEXT) = '2027';

-- Fast: compare the column directly, and index it
CREATE INDEX idx_marks_year_term ON marks (year, term);
SELECT student_id, subject_id, score FROM marks WHERE year = 2027 AND term = 1;
```

### 15.4 Making test data (PostgreSQL)

```sql
-- A separate practice table with 500,000 random marks
CREATE TABLE big_marks AS
SELECT g                    AS id,
       1 + (g % 5000)       AS student_id,
       1 + (g % 10)         AS subject_id,
       1 + (g % 3)          AS term,
       2020 + (g % 8)       AS year,
       ROUND((RANDOM() * 100)::NUMERIC, 2) AS score
FROM generate_series(1, 500000) AS g;

EXPLAIN ANALYZE SELECT * FROM big_marks WHERE student_id = 42;   -- Seq Scan: note the time
CREATE INDEX idx_big_student ON big_marks (student_id);
EXPLAIN ANALYZE SELECT * FROM big_marks WHERE student_id = 42;   -- Index or Bitmap Scan: much faster

DROP TABLE big_marks;      -- clean up
```

Compare the *Execution Time* line in the two plans.

### 15.5 Database maintenance

- **PostgreSQL**: `VACUUM ANALYZE;` reclaims space from deleted rows and updates statistics (autovacuum normally does this for you).
- **MySQL**: `OPTIMIZE TABLE marks;` rebuilds a table after many deletes.
- **SQLite**: `VACUUM;` shrinks the file.
- Find slow queries: the slow query log in MySQL (`slow_query_log = ON`) or the `pg_stat_statements` extension in PostgreSQL.

## 16. Backup, restore, import and export

A backup you have never restored is not a backup: schedule backups, keep a copy off the server, and practise restoring.

### 16.1 Backing up and restoring

These commands run in the terminal (Command Prompt or PowerShell on Windows), not inside the SQL prompt.

**SQLite**

```
sqlite3 shule.db ".backup shule_backup.db"      # exact copy, safe while in use
sqlite3 shule.db .dump > shule.sql               # SQL text file
sqlite3 restored.db < shule.sql                  # restore from the text file
```

**MySQL**

```
mysqldump -u root -p shule > shule_2027-01-15.sql            # one database
mysqldump -u root -p --all-databases > everything.sql       # all databases
mysql -u root -p -e "CREATE DATABASE shule_restored"
mysql -u root -p shule_restored < shule_2027-01-15.sql       # restore
```

**PostgreSQL**

```
pg_dump -U postgres -d shule -F c -f shule_2027-01-15.dump   # compressed custom format
createdb -U postgres shule_restored
pg_restore -U postgres -d shule_restored shule_2027-01-15.dump

pg_dump -U postgres -d shule > shule.sql                     # plain SQL alternative
psql -U postgres -d shule_restored -f shule.sql
```

### 16.2 Automating backups

**Linux**: add a line with `crontab -e` to back up every night at 2 a.m.:

```
0 2 * * * pg_dump -U postgres -d shule -F c -f /backups/shule_$(date +\%F).dump
```

**Windows**: put the backup command in a `.bat` file and schedule it with **Task Scheduler** (Start, type *Task Scheduler*, *Create Basic Task*). Store the password in `%APPDATA%\postgresql\pgpass.conf` (PostgreSQL) or a MySQL option file instead of in the script.

Keep at least one recent copy away from the server, such as cloud storage or an external drive.

### 16.3 Exporting to CSV (for Excel)

```
-- SQLite
.headers on
.mode csv
.output students.csv
SELECT * FROM students;
.output stdout
```

```sql
-- PostgreSQL (psql): \copy runs on your computer, so no special server rights are needed
\copy (SELECT * FROM report_cards) TO 'report_cards.csv' WITH CSV HEADER

-- MySQL: writes on the server, into the folder allowed by secure_file_priv
SELECT * FROM students
INTO OUTFILE '/var/lib/mysql-files/students.csv'
FIELDS TERMINATED BY ',' ENCLOSED BY '"' LINES TERMINATED BY '\n';
```

Graphical tools (DB Browser, MySQL Workbench, pgAdmin, DBeaver) also export results to CSV or Excel with a right-click.

### 16.4 Importing from CSV

Save the Excel sheet as **CSV UTF-8**, with column headings in the first row that match the table’s columns.

```
-- SQLite
.mode csv
.import --skip 1 new_students.csv students
```

```sql
-- PostgreSQL
\copy students (adm_no, first_name, last_name, gender, date_of_birth, class_id) FROM 'new_students.csv' WITH CSV HEADER

-- MySQL (the client may need --local-infile=1)
LOAD DATA LOCAL INFILE 'new_students.csv'
INTO TABLE students
FIELDS TERMINATED BY ',' ENCLOSED BY '"'
IGNORE 1 LINES
(adm_no, first_name, last_name, gender, date_of_birth, class_id);
```

Common import problems: dates in the wrong format (use YYYY-MM-DD), extra spaces, a comma inside a name without quotes, and Excel removing leading zeros from phone numbers (format the column as text before saving).

### 16.5 Migrating between databases

A SQLite dump rarely loads into MySQL or PostgreSQL unchanged because types and quoting differ. Options: export each table to CSV and import it, use DBeaver’s *Data Transfer* tool, or use **pgloader** (`sudo apt install pgloader`) to move SQLite or MySQL data into PostgreSQL.

## 17. Practice exercises with answers

Work on a fresh copy of the sample data: drop the tables, then run 3.4 and 4.2 again, because examples in sections 4, 11 and 13 change some values. Try each exercise before opening its answer.

### Level 1: Basics (sections 3 to 6)

1. List the first names and dates of birth of all boys, youngest first.
2. How many learners owe fees?
3. Which teacher has no phone number recorded?
4. List learners whose first name ends with the letter *a*.
5. Add a new subject, Agriculture (subject\_id 5), taught by John Kiprop.

- Answers to Level 1
  1. `SELECT first_name, date_of_birth FROM students WHERE gender = 'M' ORDER BY date_of_birth DESC;` gives Brian (2014-01-19), Hassan (2013-03-08), Amani (2012-04-15), Kevin (2012-02-11).
  2. `SELECT COUNT(*) FROM students WHERE fees_balance > 0;` gives 4.
  3. `SELECT first_name, last_name FROM teachers WHERE phone IS NULL;` gives Fatuma Hassan.
  4. `SELECT first_name FROM students WHERE first_name LIKE '%a';` gives Halima, Neema.
  5. `INSERT INTO subjects (subject_id, subject_name, teacher_id) VALUES (5, 'Agriculture', 4);`

### Level 2: Joins and grouping (sections 6 to 8)

6. Show each subject’s name and mean score, highest mean first.
7. Show each class name with its number of learners.
8. List every mark below 50 with the learner’s name and the subject name.
9. List all teachers with the subjects they teach, including teachers who teach none (do this before exercise 5, or John will show Agriculture).
10. Show the total fees owed per class, labelling learners without a class as “No class”.

- Answers to Level 2

  6. `SELECT sub.subject_name, ROUND(AVG(m.score), 2) AS mean FROM marks m JOIN subjects sub ON m.subject_id = sub.subject_id GROUP BY sub.subject_name ORDER BY mean DESC;` gives Integrated Science 71.75, English 70.75, Mathematics 69.33.
  7. `SELECT c.class_name, COUNT(s.student_id) AS learners FROM classes c LEFT JOIN students s ON s.class_id = c.class_id GROUP BY c.class_name;` gives Grade 7 East 1, Grade 8 East 1, Grade 9 East 3, Grade 9 West 2.
  8. `SELECT s.first_name, sub.subject_name, m.score FROM marks m JOIN students s ON s.student_id = m.student_id JOIN subjects sub ON sub.subject_id = m.subject_id WHERE m.score < 50;` gives Kevin, Mathematics, 40.
  9. `SELECT t.first_name, t.last_name, sub.subject_name FROM teachers t LEFT JOIN subjects sub ON sub.teacher_id = t.teacher_id;` gives Mary English, Peter Mathematics, Fatuma Integrated Science, John NULL.
  10. `SELECT COALESCE(c.class_name, 'No class') AS class, SUM(s.fees_balance) AS owed FROM students s LEFT JOIN classes c ON s.class_id = c.class_id GROUP BY COALESCE(c.class_name, 'No class');` gives Grade 7 East 0, Grade 8 East 1200, Grade 9 East 2500, Grade 9 West 4000, No class 3000 (total 10700).

### Level 3: Advanced (sections 9 to 13)

11. Find the top learner in each subject.
12. Find each learner’s best subject.
13. Rank all learners by their overall mean using DENSE\_RANK.
14. Create a view `class_list` showing class name, full name and gender, and use it to list Grade 9 West.
15. Write a transaction that moves Hassan into Grade 8 East and reduces his balance by 1,000, so that both changes happen or neither does.
16. Design: the school library lends books to learners. Design normalised tables for books, copies and borrowings, with keys.

- Answers to Level 3

  11.

  ```sql
  WITH ranked AS (
      SELECT sub.subject_name, s.first_name, m.score,
             RANK() OVER (PARTITION BY m.subject_id ORDER BY m.score DESC) AS r
      FROM marks m
      JOIN students s   ON s.student_id = m.student_id
      JOIN subjects sub ON sub.subject_id = m.subject_id
  )
  SELECT subject_name, first_name, score FROM ranked WHERE r = 1;
  ```

  Result: Mathematics Wanjiru 91, English Wanjiru 88, Integrated Science Amani 82.

  12. Same pattern with `PARTITION BY m.student_id ORDER BY m.score DESC`. Result: Amani Integrated Science 82, Wanjiru Mathematics 91, Halima English 72, Kevin English 58, Neema Mathematics 85, Faith Integrated Science 70.
  13.

  ```sql
  SELECT s.first_name, ROUND(AVG(m.score), 2) AS mean,
         DENSE_RANK() OVER (ORDER BY AVG(m.score) DESC) AS position
  FROM students s JOIN marks m ON m.student_id = s.student_id
  GROUP BY s.student_id, s.first_name;
  ```

  Result: Neema 85.00 (1), Wanjiru 84.67 (2), Amani 75.00 (3), Faith 68.50 (4), Halima 62.33 (5), Kevin 49.00 (6).

  14.

  ```sql
  CREATE VIEW class_list AS
  SELECT c.class_name, s.first_name || ' ' || s.last_name AS full_name, s.gender
  FROM students s JOIN classes c ON c.class_id = s.class_id;
  
  SELECT * FROM class_list WHERE class_name = 'Grade 9 West';   -- Halima Abdi F, Kevin Kiprotich M
  ```

  15.

  ```sql
  BEGIN;
  UPDATE students SET class_id = 2 WHERE student_id = 8;
  UPDATE students SET fees_balance = fees_balance - 1000 WHERE student_id = 8;
  COMMIT;          -- Hassan: class 2, balance 2000
  ```

  16. One possible design:
  - `books (book_id PK, isbn UNIQUE, title, author, publisher, year)`: one row per title.
  - `book_copies (copy_id PK, book_id FK, accession_no UNIQUE, condition)`: one row per physical copy, because a school owns many copies of the same textbook.
  - `borrowings (borrowing_id PK, copy_id FK, student_id FK, borrowed_on, due_on, returned_on NULL)`: one row per loan; `returned_on` stays NULL until the book comes back.

  Books currently out: `SELECT * FROM borrowings WHERE returned_on IS NULL;`. Overdue: add `AND due_on < CURRENT_DATE`.

### Where to go next

- Official manuals: sqlite.org/docs.html, dev.mysql.com/doc, postgresql.org/docs.
- Practice sites: SQLBolt, the SQL Murder Mystery, and the database problems on HackerRank and LeetCode.
- Next step for web development: the companion **Django notes**, where Django builds these tables and writes most SQL for you.
