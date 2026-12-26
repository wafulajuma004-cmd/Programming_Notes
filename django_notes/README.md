# Django notes: from basics to advanced

Wafula Juma · December 2026

> The Word and PDF versions of these notes are in this folder. They pair with the [SQL notes](../sql_notes/), which cover the database side of what Django's ORM does for you.

## 1. Introduction

Django is a free Python framework for building websites and web applications quickly and securely. These notes build one project throughout, a school portal called **Shule Portal**, from installing Python to putting the site online. The current release in December 2026 is Django 6.1 (5.2 is the long-term support release). The companion **SQL notes** explain the database ideas Django uses.

### What Django gives you

- **ORM** (Object-Relational Mapper): you describe tables as Python classes and Django writes the SQL.
- **Admin site**: a ready-made back office for adding and editing data.
- **URL routing, templates and forms**, with validation.
- **Authentication**: users, passwords, login, groups and permissions.
- **Security**: built-in protection against SQL injection, cross-site scripting (XSS), cross-site request forgery (CSRF) and clickjacking.
- **“Batteries included”**: sessions, messages, caching, email, internationalisation, testing tools.

Sites built with Django include Instagram, Pinterest, Mozilla and Disqus.

### How the web works, briefly

1. A **browser** (client) sends an HTTP **request** to a URL, such as `GET /students/`.
2. The **server** runs code that decides what to send back.
3. It returns an HTTP **response**: usually an HTML page, sometimes JSON data, a file, or a redirect.
4. Common methods: **GET** reads, **POST** sends a form, **PUT/PATCH** updates, **DELETE** removes.
5. Common status codes: **200** OK, **301/302** redirect, **403** forbidden, **404** not found, **500** server error.

### MVT: Model, View, Template

| Part | Job | File |
| --- | --- | --- |
| Model | Defines the data and talks to the database | `models.py` |
| View | Receives a request, gets data, chooses a response | `views.py` |
| Template | The HTML page, with placeholders for data | `templates/*.html` |
| URLconf | Maps each URL to a view | `urls.py` |

Django’s View plays the role the Controller plays in other frameworks’ MVC pattern.

*Diagram: Every request passes through a URL, a view, then a template (request and response cycle · MVT)*

+ Browser · the user
+ URLconf · urls.py
+ View · views.py
+ Model · models.py
+ Database · SQL tables
+ Template · templates/\*.html
+ Browser → URLconf: request
+ URLconf → View: calls
+ View → Model: query
+ Model ↔ Database: SQL
+ View → Template: data (context)
+ Template → Browser: HTML response

The URLconf picks a view; the view asks models for data, which Django turns into SQL; the view then passes the data to a template, and the finished HTML goes back to the browser.

### What you should know first

- Basic Python: variables, lists, dictionaries, functions, classes, `import`.
- Basic HTML: tags, links, forms.
- Basic SQL helps (see the SQL notes) but is not required.

### Conventions in these notes

- Lines starting with `$` or shown in plain code blocks are typed in the terminal; leave out the `$`.
- On Windows, use `py` where Linux and macOS use `python3`. Inside an active virtual environment, `python` works everywhere.
- File paths are shown relative to the project folder, such as `school/models.py`.

## 2. Installations

You need Python 3.12 or newer, a code editor, Git, and a virtual environment for each project; Django itself is installed inside that environment with pip. Django 6.1 supports Python 3.12, 3.13, 3.14 and 3.15 ([Django installation FAQ](https://docs.djangoproject.com/en/6.1/faq/install/)).

### 2.1 Python

**Windows**

1. Go to python.org/downloads and download the latest Python 3 release (3.14 at the time of writing).
2. With the classic installer, tick **Add python.exe to PATH** on the first screen, then click **Install Now**. If python.org offers the **Python Install Manager** instead, install it and run `py install 3.14` in a terminal.
3. Open a new Command Prompt and check:

```
py --version
py -m pip --version
```

**Linux (Ubuntu/Debian)**: Python 3 is usually installed; add the tools for virtual environments:

```
sudo apt update
sudo apt install python3 python3-venv python3-pip
python3 --version
```

If your distribution’s Python is older than 3.12, install a newer one from the deadsnakes PPA or with `pyenv`.

**macOS**: install from python.org, or with Homebrew:

```
brew install python@3.14
python3 --version
```

### 2.2 Code editor: VS Code

1. Download from code.visualstudio.com and install.
2. Open the Extensions tab (Ctrl+Shift+X) and install **Python** (by Microsoft) and **Django** (by Baptiste Darthenay, for template highlighting).
3. After creating a virtual environment, press Ctrl+Shift+P, choose **Python: Select Interpreter**, and pick the one inside your `venv` folder.

PyCharm (Community edition is free) is a good alternative.

### 2.3 Git

- **Windows**: download from git-scm.com and accept the defaults.
- **Linux**: `sudo apt install git`
- **macOS**: `xcode-select --install` (or `brew install git`)

Then tell Git who you are, once per computer:

```
git config --global user.name "Your Name"
git config --global user.email "you@example.com"
```

### 2.4 A virtual environment for the project

A virtual environment is a private folder of packages for one project, so projects do not interfere with each other.

```
mkdir shule_portal
cd shule_portal

# Create it
py -m venv venv              # Windows
python3 -m venv venv         # Linux / macOS

# Activate it (do this every time you open a new terminal)
venv\Scripts\activate          # Windows Command Prompt
venv\Scripts\Activate.ps1      # Windows PowerShell
source venv/bin/activate       # Linux / macOS
```

The prompt now starts with `(venv)`. Type `deactivate` to leave.

If PowerShell says running scripts is disabled, run this once and try again:

```
Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
```

### 2.5 Django

With the virtual environment active:

```
python -m pip install --upgrade pip
python -m pip install django
django-admin --version          # shows 6.1.x
pip freeze > requirements.txt   # record the exact versions
```

On another computer, recreate the same environment with `pip install -r requirements.txt`. To pin the long-term support release instead, install `"django>=5.2,<5.3"`.

### 2.6 Every package used in these notes

Install each one when you reach its section, always with the virtual environment active.

| Package | Install command | Needed for | Section |
| --- | --- | --- | --- |
| Django | `pip install django` | everything | 2 |
| Pillow | `pip install pillow` | `ImageField` (photos) | 11 |
| psycopg 3 | `pip install "psycopg[binary]"` | PostgreSQL | 12 |
| mysqlclient | `pip install mysqlclient` | MySQL | 12 |
| python-decouple | `pip install python-decouple` | secrets in a `.env` file | 12, 16 |
| Django REST Framework | `pip install djangorestframework` | APIs | 13 |
| django-filter | `pip install django-filter` | filtering in APIs | 13 |
| Simple JWT | `pip install djangorestframework-simplejwt` | token login for APIs | 13 |
| django-cors-headers | `pip install django-cors-headers` | APIs used by a separate front end | 13 |
| coverage | `pip install coverage` | measuring tests | 14 |
| django-debug-toolbar | `pip install django-debug-toolbar` | finding slow queries | 15 |
| Redis server + redis | see 15.6; `pip install redis` | caching, Celery | 15 |
| Celery | `pip install celery` | background tasks | 15 |
| django-crispy-forms | `pip install django-crispy-forms crispy-bootstrap5` | nicer forms (optional) | 8 |
| WhiteNoise | `pip install whitenoise` | serving static files online | 17 |
| Gunicorn | `pip install gunicorn` | production server (Linux) | 17 |

**mysqlclient on Linux** needs system libraries first:

```
sudo apt install python3-dev default-libmysqlclient-dev build-essential pkg-config
```

On macOS: `brew install mysql-client pkg-config` first. On Windows, pip normally downloads a ready-made wheel.

**Faster alternative to pip**: the `uv` tool (`pip install uv`, then `uv venv` and `uv pip install django`) does the same jobs much faster. Everything in these notes works with either.

## 3. First project and app

A Django **project** is the whole website and its settings; an **app** is one part of it with a single job, such as `school` (learners, classes, marks) or `fees`. One project usually holds several apps.

### 3.1 Create the project

Inside `shule_portal`, with `(venv)` active:

```
django-admin startproject config .
```

The dot means “create it here”, which avoids an extra nested folder. Naming the settings package `config` keeps it clearly separate from your apps.

### 3.2 Run the development server

```
python manage.py migrate        # creates the default tables (users, sessions)
python manage.py runserver      # starts the site at http://127.0.0.1:8000/
```

Open the address in a browser: the rocket page means Django works. Press Ctrl+C in the terminal to stop the server. Use `python manage.py runserver 8080` to use another port. The development server is for your own computer only, never for a live site.

### 3.3 Create an app

```
python manage.py startapp school
```

Then register it in `config/settings.py`:

```python
INSTALLED_APPS = [
    "django.contrib.admin",
    "django.contrib.auth",
    "django.contrib.contenttypes",
    "django.contrib.sessions",
    "django.contrib.messages",
    "django.contrib.staticfiles",
    "school",                       # your app
]
```

### 3.4 Project structure

```
shule_portal/
    manage.py            # command-line tool for this project
    venv/                # virtual environment (not your code)
    config/
        __init__.py
        settings.py      # all settings
        urls.py          # the project's main URL list
        asgi.py          # entry point for async servers
        wsgi.py          # entry point for normal servers
    school/
        __init__.py
        admin.py         # register models with the admin site
        apps.py          # app configuration
        migrations/      # database change files
        models.py        # data structure
        tests.py         # tests
        views.py         # request handlers
```

You will add `school/urls.py`, `school/forms.py` and the folders `templates/` and `static/` yourself.

### 3.5 Settings to change first

```python
# config/settings.py
LANGUAGE_CODE = "en-us"
TIME_ZONE = "Africa/Nairobi"
USE_I18N = True
USE_TZ = True          # store times in UTC, show them in Nairobi time
```

Other important settings: `DEBUG` (True only while developing), `SECRET_KEY` (keep it private), `ALLOWED_HOSTS` (the domain names allowed to serve the site) and `DATABASES` (SQLite by default). Section 16 shows how to keep these safe.

### 3.6 Create an admin user

```
python manage.py createsuperuser
```

Enter a username, email and password, then visit http://127.0.0.1:8000/admin/ and log in.

### 3.7 Common manage.py commands

| Command | What it does |
| --- | --- |
| `runserver` | start the development server |
| `startapp name` | create a new app |
| `makemigrations` | write migration files from model changes |
| `migrate` | apply migrations to the database |
| `createsuperuser` | create an admin account |
| `shell` | Python shell with Django loaded |
| `dbshell` | open the database’s own SQL prompt |
| `check` | look for common problems |
| `test` | run the tests |
| `collectstatic` | gather static files for deployment |
| `showmigrations` | list migrations and whether they are applied |
| `sqlmigrate app 0001` | show the SQL a migration will run |

### 3.8 Save your work with Git

Create a file `.gitignore` in the project folder:

```
venv/
__pycache__/
*.pyc
db.sqlite3
.env
media/
staticfiles/
```

Then:

```
git init
git add .
git commit -m "Start Shule Portal project"
```

## 4. URLs and views

A view is a Python function (or class) that takes a request and returns a response; the URLconf decides which view handles which address.

### 4.1 The first view

```python
# school/views.py
from django.http import HttpResponse

def home(request):
    return HttpResponse("<h1>Karibu Shule Portal</h1>")
```

```python
# school/urls.py  (create this file)
from django.urls import path
from . import views

app_name = "school"            # namespace for URL names

urlpatterns = [
    path("", views.home, name="home"),
]
```

```python
# config/urls.py
from django.contrib import admin
from django.urls import path, include

urlpatterns = [
    path("admin/", admin.site.urls),
    path("", include("school.urls")),     # hand the rest to the school app
]
```

Visit http://127.0.0.1:8000/ to see the heading.

### 4.2 Capturing values from the URL

```python
# school/urls.py
urlpatterns = [
    path("", views.home, name="home"),
    path("grade/<int:grade>/", views.grade_page, name="grade"),
    path("student/<str:adm_no>/", views.student_page, name="student"),
]
```

```python
# school/views.py
def grade_page(request, grade):
    return HttpResponse(f"Learners in Grade {grade}")

def student_page(request, adm_no):
    return HttpResponse(f"Profile of {adm_no}")
```

| Converter | Matches | Example |
| --- | --- | --- |
| `str` | any text without `/` (the default) | `ADM001` |
| `int` | zero or a positive whole number | `9` |
| `slug` | letters, numbers, hyphens, underscores | `grade-9-east` |
| `uuid` | a UUID | `075194d3-6885-417e-a8a8-6c931e272f00` |
| `path` | any text, including `/` | `reports/2027/term1` |

For complex patterns, `re_path()` accepts a regular expression.

### 4.3 The request object

```python
def info(request):
    request.method            # "GET" or "POST"
    request.GET.get("q")      # ?q=kamau in the address
    request.POST.get("name")  # data from a submitted form
    request.user              # the logged-in user (or AnonymousUser)
    request.path              # "/info/"
    request.FILES             # uploaded files
    request.headers["User-Agent"]
    ...
```

### 4.4 Kinds of response

```python
from django.http import HttpResponse, JsonResponse, Http404
from django.shortcuts import render, redirect

def examples(request):
    return HttpResponse("plain text or HTML")
    return JsonResponse({"school": "Shule", "learners": 8})        # JSON data
    return render(request, "school/home.html", {"title": "Home"})  # template (section 5)
    return redirect("school:home")                                  # send the browser elsewhere
    raise Http404("Not found")                                      # 404 page
```

(Only the first `return` runs; the list shows the options.)

### 4.5 Naming URLs and reversing them

Never type addresses by hand inside code; use the URL’s name so it can change in one place.

```python
from django.urls import reverse
reverse("school:grade", args=[9])          # "/grade/9/"
reverse("school:student", kwargs={"adm_no": "ADM001"})
redirect("school:grade", grade=9)
```

In templates: `{% url 'school:grade' 9 %}`.

### 4.6 Allowing only certain methods

```python
from django.views.decorators.http import require_http_methods, require_POST

@require_POST
def delete_student(request, pk):
    ...
```

A GET request to this view gets a 405 error, so a link or a search engine can never delete data by accident.

## 5. Templates and static files

Templates are HTML files with placeholders that Django fills with data; static files are the CSS, JavaScript and images that do not change.

### 5.1 Where templates live

Create a project-wide folder `templates/` next to `manage.py`, and tell Django about it:

```python
# config/settings.py
TEMPLATES = [
    {
        "BACKEND": "django.template.backends.django.DjangoTemplates",
        "DIRS": [BASE_DIR / "templates"],
        "APP_DIRS": True,          # also look in each app's templates/ folder
        "OPTIONS": {"context_processors": [
            "django.template.context_processors.request",
            "django.contrib.auth.context_processors.auth",
            "django.contrib.messages.context_processors.messages",
        ]},
    },
]
```

Inside an app, put templates in `school/templates/school/` (the app name twice). This avoids clashes when two apps both have `list.html`.

### 5.2 Rendering a template

```python
# school/views.py
from django.shortcuts import render

def home(request):
    context = {
        "school_name": "Shule Portal",
        "term": 1,
        "subjects": ["Mathematics", "English", "Integrated Science"],
    }
    return render(request, "school/home.html", context)
```

### 5.3 Template language

```html
<!-- school/templates/school/home.html -->
<h1>{{ school_name }}</h1>                 <!-- a variable -->
<p>Term {{ term }}, {{ "now"|date:"Y" }}</p>

{% if subjects %}
  <ul>
  {% for s in subjects %}
    <li>{{ forloop.counter }}. {{ s|upper }}</li>
  {% empty %}
    <li>No subjects yet.</li>
  {% endfor %}
  </ul>
{% endif %}

{# This is a template comment #}
```

| Syntax | Use |
| --- | --- |
| `{{ variable }}` | print a value; `{{ student.first_name }}` reads an attribute |
| `{% tag %}` | logic: `if`, `for`, `url`, `include`, `block`, `csrf_token` |
| `{{ value\|filter }}` | change a value for display |
| `{# ... #}` | comment |

Useful filters: `upper`, `lower`, `title`, `length`, `default:"none"`, `date:"d M Y"`, `floatformat:2`, `truncatewords:20`, `linebreaks`, `pluralize`, `intcomma` (needs `django.contrib.humanize` in INSTALLED\_APPS).

Django **escapes** HTML in variables automatically, so a learner’s name containing `<script>` is shown as text, not run. Only use the `safe` filter on content you fully trust.

### 5.4 Template inheritance

A base template holds the shared layout; each page fills in blocks.

```html
<!-- templates/base.html -->
{% load static %}
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>{% block title %}Shule Portal{% endblock %}</title>
  <link href="https://cdn.jsdelivr.net/npm/bootstrap@5.3.3/dist/css/bootstrap.min.css" rel="stylesheet">
  <link href="{% static 'css/site.css' %}" rel="stylesheet">
</head>
<body>
  {% include "partials/navbar.html" %}
  <main class="container py-4">
    {% for message in messages %}
      <div class="alert alert-{{ message.tags }}">{{ message }}</div>
    {% endfor %}
    {% block content %}{% endblock %}
  </main>
</body>
</html>
```

```html
<!-- school/templates/school/home.html -->
{% extends "base.html" %}
{% block title %}Home | Shule Portal{% endblock %}
{% block content %}
  <h1>{{ school_name }}</h1>
{% endblock %}
```

`{% extends %}` must be the first tag in the file. Django 6.0 also added **template partials** (`{% partialdef name %}...{% endpartialdef %}` and `{% partial name %}`) for reusing a piece of a template inside the same file.

### 5.5 Links between pages

```html
<a href="{% url 'school:home' %}">Home</a>
<a href="{% url 'school:student' student.adm_no %}">{{ student.first_name }}</a>
```

### 5.6 Static files

```python
# config/settings.py
STATIC_URL = "static/"
STATICFILES_DIRS = [BASE_DIR / "static"]      # your own CSS, JS, images
STATIC_ROOT = BASE_DIR / "staticfiles"         # where collectstatic copies them (deployment)
```

```
static/
    css/site.css
    js/app.js
    img/logo.png
```

```html
{% load static %}
<img src="{% static 'img/logo.png' %}" alt="School logo">
<script src="{% static 'js/app.js' %}"></script>
```

The development server serves static files automatically while `DEBUG = True`. For a live site, see section 17.

### 5.7 A custom filter

```python
# school/templatetags/__init__.py   (empty file)
# school/templatetags/school_extras.py
from django import template

register = template.Library()

@register.filter
def grade(score):
    """Turn a score into a letter grade (example scale only)."""
    if score is None:
        return "-"
    if score >= 80: return "A"
    if score >= 65: return "B"
    if score >= 50: return "C"
    return "D"
```

```html
{% load school_extras %}
{{ mark.score }} ({{ mark.score|grade }})
```

Restart `runserver` after creating a `templatetags` folder.

## 6. Models, migrations and the admin site

A model is a Python class that describes one database table; each attribute is a column. Django creates and changes the tables for you through migrations.

### 6.1 The Shule Portal models

These match the `shule` tables in the SQL notes.

```python
# school/models.py
from django.db import models
from django.core.validators import MinValueValidator, MaxValueValidator


class ClassRoom(models.Model):                       # "Class" is a Python keyword
    name = models.CharField(max_length=20, unique=True)        # "Grade 9 East"
    grade = models.PositiveSmallIntegerField(
        validators=[MinValueValidator(1), MaxValueValidator(12)])

    class Meta:
        ordering = ["grade", "name"]

    def __str__(self):
        return self.name


class Teacher(models.Model):
    tsc_number = models.CharField(max_length=10, unique=True)
    first_name = models.CharField(max_length=30)
    last_name = models.CharField(max_length=30)
    phone = models.CharField(max_length=15, blank=True)
    hired_on = models.DateField(null=True, blank=True)

    def __str__(self):
        return f"{self.first_name} {self.last_name}"


class Student(models.Model):
    class Gender(models.TextChoices):
        MALE = "M", "Male"
        FEMALE = "F", "Female"

    adm_no = models.CharField("admission number", max_length=10, unique=True)
    first_name = models.CharField(max_length=30)
    last_name = models.CharField(max_length=30)
    gender = models.CharField(max_length=1, choices=Gender.choices)
    date_of_birth = models.DateField(null=True, blank=True)
    classroom = models.ForeignKey(ClassRoom, on_delete=models.SET_NULL,
                                  null=True, blank=True, related_name="students")
    fees_balance = models.DecimalField(max_digits=10, decimal_places=2, default=0)
    created_at = models.DateTimeField(auto_now_add=True)
    updated_at = models.DateTimeField(auto_now=True)

    class Meta:
        ordering = ["last_name", "first_name"]

    def __str__(self):
        return f"{self.adm_no} {self.first_name} {self.last_name}"

    @property
    def full_name(self):
        return f"{self.first_name} {self.last_name}"


class Subject(models.Model):
    name = models.CharField(max_length=40, unique=True)
    teacher = models.ForeignKey(Teacher, on_delete=models.SET_NULL,
                                null=True, blank=True, related_name="subjects")

    def __str__(self):
        return self.name


class Mark(models.Model):
    class Term(models.IntegerChoices):
        ONE = 1, "Term 1"
        TWO = 2, "Term 2"
        THREE = 3, "Term 3"

    student = models.ForeignKey(Student, on_delete=models.CASCADE, related_name="marks")
    subject = models.ForeignKey(Subject, on_delete=models.PROTECT, related_name="marks")
    term = models.PositiveSmallIntegerField(choices=Term.choices)
    year = models.PositiveSmallIntegerField()
    score = models.DecimalField(max_digits=5, decimal_places=2,
        validators=[MinValueValidator(0), MaxValueValidator(100)])

    class Meta:
        constraints = [
            models.UniqueConstraint(fields=["student", "subject", "term", "year"],
                                    name="one_mark_per_subject_per_term"),
        ]

    def __str__(self):
        return f"{self.student} {self.subject} T{self.term} {self.year}: {self.score}"
```

Django adds an `id` primary key to every model automatically.

### 6.2 Common field types

| Field | Stores | SQL equivalent |
| --- | --- | --- |
| CharField(max\_length=n) | short text | VARCHAR(n) |
| TextField | long text | TEXT |
| IntegerField, PositiveSmallIntegerField | whole numbers | INTEGER, SMALLINT |
| DecimalField(max\_digits, decimal\_places) | exact decimals (money, marks) | NUMERIC |
| FloatField | approximate decimals | REAL / DOUBLE |
| BooleanField | True/False | BOOLEAN |
| DateField, DateTimeField, TimeField | dates and times | DATE, TIMESTAMP |
| EmailField, URLField, SlugField | validated text | VARCHAR |
| ImageField, FileField | uploaded files (path stored) | VARCHAR |
| JSONField | JSON data | JSONB / JSON |
| ForeignKey | many-to-one link | foreign key column |
| OneToOneField | one-to-one link | unique foreign key |
| ManyToManyField | many-to-many link | junction table (created for you) |

### 6.3 Field options

| Option | Meaning |
| --- | --- |
| `null=True` | the database column may be NULL |
| `blank=True` | forms may leave it empty |
| `default=` | value used when none is given |
| `unique=True` | no duplicates |
| `choices=` | allowed values, shown as a dropdown |
| `verbose_name` / first argument | human label (“admission number”) |
| `help_text=` | hint shown in forms |
| `db_index=True` | add an index |

For text fields, prefer `blank=True` without `null=True`, so “empty” is always the empty string.

### 6.4 What happens on delete (`on_delete`)

| Option | When the parent is deleted |
| --- | --- |
| CASCADE | delete the children too (a student’s marks) |
| PROTECT | refuse the delete while children exist (a subject that has marks) |
| SET\_NULL | set the link to NULL (needs `null=True`) |
| SET\_DEFAULT | set the link to its default |
| RESTRICT | like PROTECT, with some exceptions for cascades |
| DO\_NOTHING | leave it to the database (rarely right) |

### 6.5 Migrations

```
python manage.py makemigrations        # Django writes school/migrations/0001_initial.py
python manage.py migrate               # applies it: the tables are created
python manage.py sqlmigrate school 0001   # see the SQL it ran
```

Repeat `makemigrations` and `migrate` every time you change a model. Commit migration files to Git; never delete them on a shared or live project.

If you add a required field to a table that already has rows, Django asks for a one-off default. Give one, or make the field `null=True` first.

### 6.6 The admin site

```python
# school/admin.py
from django.contrib import admin
from .models import ClassRoom, Teacher, Student, Subject, Mark


class MarkInline(admin.TabularInline):
    model = Mark
    extra = 1


@admin.register(Student)
class StudentAdmin(admin.ModelAdmin):
    list_display = ["adm_no", "first_name", "last_name", "gender", "classroom", "fees_balance"]
    list_filter = ["gender", "classroom"]
    search_fields = ["adm_no", "first_name", "last_name"]
    list_editable = ["classroom"]
    list_per_page = 25
    inlines = [MarkInline]


@admin.register(Mark)
class MarkAdmin(admin.ModelAdmin):
    list_display = ["student", "subject", "term", "year", "score"]
    list_filter = ["subject", "term", "year"]
    autocomplete_fields = ["student"]


admin.site.register([ClassRoom, Teacher, Subject])
admin.site.site_header = "Shule Portal Administration"
```

Run `runserver`, log in at `/admin/`, and add classes, teachers, subjects and students. The admin is meant for staff; build normal pages (sections 7 to 10) for everyone else.

### 6.7 Loading sample data with fixtures

```
python manage.py dumpdata school --indent 2 > school/fixtures/sample.json
python manage.py loaddata sample
```

`dumpdata` saves the current data to a JSON file; `loaddata` loads it into any fresh database.

## 7. QuerySets and the ORM in depth

A QuerySet is Django’s description of a SELECT; it is lazy, so no SQL runs until you actually use the results. Practise everything here in `python manage.py shell`.

### 7.1 Create, read, update, delete

```python
from school.models import ClassRoom, Student, Subject, Mark

# CREATE
g9e = ClassRoom.objects.create(name="Grade 9 East", grade=9)
amani = Student.objects.create(adm_no="ADM001", first_name="Amani",
                               last_name="Otieno", gender="M", classroom=g9e)

# READ
Student.objects.all()                          # every row
Student.objects.get(adm_no="ADM001")           # exactly one (error if 0 or more than 1)
Student.objects.filter(gender="F")             # WHERE gender = 'F'
Student.objects.exclude(classroom=None)        # WHERE NOT classroom_id IS NULL
Student.objects.order_by("-fees_balance")[:3]  # ORDER BY ... DESC LIMIT 3
Student.objects.first(), Student.objects.count(), Student.objects.filter(gender="F").exists()

# UPDATE
amani.fees_balance = 1500
amani.save()
Student.objects.filter(classroom=g9e).update(fees_balance=0)   # many rows, one UPDATE

# DELETE
Student.objects.filter(adm_no="ADM999").delete()
```

### 7.2 Field lookups

Written as `field__lookup=value` (two underscores).

| Lookup | SQL | Example |
| --- | --- | --- |
| exact (default) | `=` | `filter(grade=9)` |
| iexact | case-insensitive `=` | `filter(last_name__iexact="kamau")` |
| contains / icontains | `LIKE '%x%'` | `filter(first_name__icontains="an")` |
| startswith / endswith | `LIKE 'x%'` | `filter(last_name__startswith="K")` |
| gt, gte, lt, lte | `>`, `>=`, `<`, `<=` | `filter(score__gte=50)` |
| in | `IN (...)` | `filter(grade__in=[8, 9])` |
| range | `BETWEEN` | `filter(score__range=(60, 80))` |
| isnull | `IS NULL` | `filter(classroom__isnull=True)` |
| year, month, day | date parts | `filter(date_of_birth__year=2012)` |

### 7.3 Following relationships

```python
# Forward: from a student to their class
amani.classroom.name

# Across tables in a filter (Django writes the JOIN)
Student.objects.filter(classroom__grade=9)
Mark.objects.filter(subject__name="Mathematics", student__gender="F")

# Backward, using related_name
g9e.students.all()             # learners in Grade 9 East
amani.marks.filter(term=1)     # Amani's Term 1 marks
```

### 7.4 Q objects (OR, NOT) and F expressions (column values)

```python
from django.db.models import Q, F

Student.objects.filter(Q(classroom__grade=9) | Q(fees_balance__gt=2000))   # OR
Student.objects.filter(~Q(gender="M"))                                      # NOT

# F refers to a column, so the database does the arithmetic (no lost updates)
Student.objects.filter(pk=amani.pk).update(fees_balance=F("fees_balance") - 1000)
```

### 7.5 Aggregation and annotation

```python
from django.db.models import Avg, Count, Max, Min, Sum

Mark.objects.aggregate(Avg("score"), Max("score"))
# with the SQL notes' sample data: {'score__avg': Decimal('70.4285...'), 'score__max': Decimal('91.00')}

# One value per row: annotate (GROUP BY)
Subject.objects.annotate(mean=Avg("marks__score"), entries=Count("marks")).order_by("-mean")

Student.objects.annotate(mean=Avg("marks__score")).filter(mean__gte=70)   # HAVING

ClassRoom.objects.annotate(learners=Count("students"))
```

### 7.6 values, values\_list and distinct

```python
Student.objects.values("first_name", "classroom__name")        # list of dicts
Student.objects.values_list("adm_no", flat=True)               # ["ADM001", ...]
Mark.objects.values("subject__name").annotate(mean=Avg("score"))   # GROUP BY subject
Student.objects.values("classroom").distinct()
```

### 7.7 Avoiding the N+1 problem

```python
# 1 query for the marks + 1 query per mark for its student: slow
for m in Mark.objects.all():
    print(m.student.first_name)

# One query with a JOIN
for m in Mark.objects.select_related("student", "subject"):
    print(m.student.first_name, m.subject.name)

# For reverse and many-to-many relations: 2 queries in total
for s in Student.objects.prefetch_related("marks"):
    print(s.first_name, [m.score for m in s.marks.all()])
```

Use `select_related` for ForeignKey and OneToOne going forward; `prefetch_related` for reverse ForeignKeys and ManyToMany.

### 7.8 Useful shortcuts

```python
obj, created = Subject.objects.get_or_create(name="Kiswahili")
obj, created = Mark.objects.update_or_create(
    student=amani, subject=obj, term=1, year=2027, defaults={"score": 74})

Student.objects.bulk_create([Student(adm_no=f"ADM1{i:02}", first_name="Test",
                             last_name=str(i), gender="F") for i in range(50)])

Student.objects.only("adm_no", "first_name")      # fetch fewer columns
str(Student.objects.filter(gender="F").query)    # see the SQL
```

### 7.9 Transactions

```python
from django.db import transaction

with transaction.atomic():          # both succeed or both are undone
    Student.objects.filter(pk=4).update(fees_balance=F("fees_balance") - 1500)
    Payment.objects.create(student_id=4, amount=1500, mpesa_code="SAB12CD34E")
```

(`Payment` is a model you would add for fees; see the exercises in section 18.)

### 7.10 Raw SQL when you really need it

```python
Student.objects.raw("SELECT * FROM school_student WHERE gender = %s", ["F"])

from django.db import connection
with connection.cursor() as cur:
    cur.execute("SELECT COUNT(*) FROM school_mark WHERE score < %s", [50])
    (count,) = cur.fetchone()
```

Always pass values as parameters (`%s` plus a list), never with f-strings, to prevent SQL injection. Django names tables `appname_modelname`, such as `school_student`.

### 7.11 Using QuerySets in views

```python
# school/views.py
from django.shortcuts import render, get_object_or_404
from django.db.models import Avg
from .models import Student

def student_list(request):
    q = request.GET.get("q", "")
    students = Student.objects.select_related("classroom")
    if q:
        students = students.filter(Q(first_name__icontains=q) | Q(last_name__icontains=q) | Q(adm_no__iexact=q))
    return render(request, "school/student_list.html", {"students": students, "q": q})

def student_detail(request, adm_no):
    student = get_object_or_404(Student, adm_no=adm_no)       # 404 page if missing
    marks = student.marks.select_related("subject").order_by("year", "term", "subject__name")
    mean = marks.aggregate(m=Avg("score"))["m"]
    return render(request, "school/student_detail.html",
                  {"student": student, "marks": marks, "mean": mean})
```

Remember `from django.db.models import Q` at the top of the file.

## 8. Forms and ModelForms

Django forms draw the HTML inputs, check what the user typed, and give you clean Python values; a ModelForm builds the form straight from a model and can save it.

### 8.1 A ModelForm for adding learners

```python
# school/forms.py
from django import forms
from .models import Student, Mark


class StudentForm(forms.ModelForm):
    class Meta:
        model = Student
        fields = ["adm_no", "first_name", "last_name", "gender", "date_of_birth", "classroom"]
        widgets = {
            "date_of_birth": forms.DateInput(attrs={"type": "date"}),
        }

    def clean_adm_no(self):
        adm = self.cleaned_data["adm_no"].strip().upper()
        if not adm.startswith("ADM"):
            raise forms.ValidationError("Admission numbers start with ADM.")
        return adm
```

List `fields` explicitly. Never use `fields = "__all__"` on forms the public can submit, or a user could set fields such as `fees_balance`.

### 8.2 The view: GET shows the form, POST saves it

```python
# school/views.py
from django.contrib import messages
from django.shortcuts import render, redirect, get_object_or_404
from .forms import StudentForm

def student_create(request):
    if request.method == "POST":
        form = StudentForm(request.POST)
        if form.is_valid():
            student = form.save()
            messages.success(request, f"{student.full_name} was added.")
            return redirect("school:student", adm_no=student.adm_no)
    else:
        form = StudentForm()
    return render(request, "school/student_form.html", {"form": form})


def student_edit(request, adm_no):
    student = get_object_or_404(Student, adm_no=adm_no)
    form = StudentForm(request.POST or None, instance=student)
    if request.method == "POST" and form.is_valid():
        form.save()
        messages.success(request, "Changes saved.")
        return redirect("school:student", adm_no=student.adm_no)
    return render(request, "school/student_form.html", {"form": form, "student": student})
```

After a successful POST, always **redirect** (the Post/Redirect/Get pattern), so refreshing the page does not submit the form twice.

### 8.3 The template

```html
<!-- school/templates/school/student_form.html -->
{% extends "base.html" %}
{% block content %}
<h1>{% if student %}Edit {{ student.full_name }}{% else %}Add a learner{% endif %}</h1>
<form method="post" novalidate>
  {% csrf_token %}
  {{ form.non_field_errors }}
  {% for field in form %}
    <div class="mb-3">
      <label class="form-label" for="{{ field.id_for_label }}">{{ field.label }}</label>
      {{ field }}
      {% for error in field.errors %}<div class="text-danger small">{{ error }}</div>{% endfor %}
    </div>
  {% endfor %}
  <button class="btn btn-primary">Save</button>
</form>
{% endblock %}
```

`{% csrf_token %}` is required in every POST form; without it Django rejects the form with a 403 error. Quick alternatives to the loop: `{{ form.as_div }}` or `{{ form.as_p }}`.

### 8.4 A plain Form (not tied to a model)

```python
class SearchForm(forms.Form):
    q = forms.CharField(label="Name or admission number", max_length=50, required=False)
    grade = forms.IntegerField(min_value=1, max_value=12, required=False)
```

```python
form = SearchForm(request.GET or None)
if form.is_valid():
    q = form.cleaned_data["q"]
```

### 8.5 Validation that compares fields

```python
class MarkForm(forms.ModelForm):
    class Meta:
        model = Mark
        fields = ["student", "subject", "term", "year", "score"]

    def clean(self):
        data = super().clean()
        if data.get("year") and data["year"] > 2030:
            self.add_error("year", "Check the year.")
        return data
```

Model validators (such as the 0 to 100 limit on `score`) and unique constraints are checked automatically by `is_valid()`.

### 8.6 Formsets: many forms on one page

Useful for entering a whole class’s marks at once.

```python
from django.forms import modelformset_factory

MarkFormSet = modelformset_factory(Mark, fields=["student", "score"], extra=0)
formset = MarkFormSet(request.POST or None,
                      queryset=Mark.objects.filter(subject_id=1, term=1, year=2027))
if request.method == "POST" and formset.is_valid():
    formset.save()
```

In the template: `{{ formset.management_form }}` and then a loop over `formset`.

### 8.7 Nicer forms with crispy-forms (optional)

```
pip install django-crispy-forms crispy-bootstrap5
```

```python
# config/settings.py
INSTALLED_APPS += ["crispy_forms", "crispy_bootstrap5"]
CRISPY_ALLOWED_TEMPLATE_PACKS = "bootstrap5"
CRISPY_TEMPLATE_PACK = "bootstrap5"
```

```html
{% load crispy_forms_tags %}
<form method="post">{% csrf_token %}{{ form|crispy }}<button class="btn btn-primary">Save</button></form>
```

## 9. Authentication and permissions

Django already has users, hashed passwords, login and logout, password reset, groups and permissions; you mostly connect them to your URLs and templates.

### 9.1 Start with a custom user model

Do this **before the first `migrate`** of a new project. Changing the user model later is difficult, and a custom one lets you add fields such as a phone number or a role.

If you already ran `migrate` in section 3 and the database holds only practice data, delete `db.sqlite3` and the numbered files in each app’s `migrations/` folder (keep `__init__.py`), add the custom user model below, then run `makemigrations` and `migrate` again.

```
python manage.py startapp accounts
```

```python
# accounts/models.py
from django.contrib.auth.models import AbstractUser
from django.db import models

class User(AbstractUser):
    class Role(models.TextChoices):
        ADMIN = "admin", "Administrator"
        TEACHER = "teacher", "Teacher"
        BURSAR = "bursar", "Bursar"
        PARENT = "parent", "Parent"

    role = models.CharField(max_length=10, choices=Role.choices, default=Role.TEACHER)
    phone = models.CharField(max_length=15, blank=True)
```

```python
# config/settings.py
INSTALLED_APPS += ["accounts"]
AUTH_USER_MODEL = "accounts.User"
```

```python
# accounts/admin.py
from django.contrib import admin
from django.contrib.auth.admin import UserAdmin
from .models import User

@admin.register(User)
class CustomUserAdmin(UserAdmin):
    fieldsets = UserAdmin.fieldsets + (("School", {"fields": ("role", "phone")}),)
```

In other models, refer to users with `settings.AUTH_USER_MODEL`, never by importing `User` directly:

```python
from django.conf import settings
recorded_by = models.ForeignKey(settings.AUTH_USER_MODEL, on_delete=models.SET_NULL, null=True)
```

### 9.2 Login and logout pages

```python
# config/urls.py
urlpatterns = [
    path("admin/", admin.site.urls),
    path("accounts/", include("django.contrib.auth.urls")),   # login, logout, password reset
    path("", include("school.urls")),
]
```

```python
# config/settings.py
LOGIN_URL = "login"
LOGIN_REDIRECT_URL = "school:home"
LOGOUT_REDIRECT_URL = "login"
```

```html
<!-- templates/registration/login.html -->
{% extends "base.html" %}
{% block content %}
<h1>Log in</h1>
<form method="post">
  {% csrf_token %}
  {{ form.as_div }}
  <input type="hidden" name="next" value="{{ next }}">
  <button class="btn btn-primary">Log in</button>
</form>
<a href="{% url 'password_reset' %}">Forgot password?</a>
{% endblock %}
```

Logging out must be a **POST** request (since Django 5.0), so use a small form, not a link:

```html
{% if user.is_authenticated %}
  Hello, {{ user.first_name|default:user.username }}
  <form method="post" action="{% url 'logout' %}" class="d-inline">
    {% csrf_token %}<button class="btn btn-link">Log out</button>
  </form>
{% else %}
  <a href="{% url 'login' %}">Log in</a>
{% endif %}
```

### 9.3 Protecting views

```python
from django.contrib.auth.decorators import login_required, permission_required

@login_required
def student_list(request):
    ...

@permission_required("school.change_mark", raise_exception=True)   # 403 if not allowed
def enter_marks(request):
    ...
```

For whole sites that are private, Django 5.1 added `LoginRequiredMiddleware`: add `"django.contrib.auth.middleware.LoginRequiredMiddleware"` to `MIDDLEWARE`, then mark public views with `@login_not_required`.

### 9.4 Permissions and groups

For every model Django creates four permissions: `add_`, `change_`, `delete_` and `view_` (for example `school.change_mark`).

- Create **groups** in the admin, such as *Teachers* (view students, add and change marks) and *Bursar* (view students, change fees).
- Put users into groups; they receive the group’s permissions.
- Check in code: `request.user.has_perm("school.change_mark")`.
- Check in templates: `{% if perms.school.change_mark %}...{% endif %}`.

Custom permissions:

```python
class Mark(models.Model):
    ...
    class Meta:
        permissions = [("publish_results", "Can publish term results")]
```

### 9.5 Row-level rules: “only your own subjects”

Permissions are per model. To limit a teacher to their own subjects, filter in the view:

```python
@login_required
def my_marks(request):
    marks = Mark.objects.filter(subject__teacher__tsc_number=request.user.username)
    ...
```

(This assumes teachers log in with their TSC number; linking `Teacher` to `User` with a OneToOneField is the cleaner design.)

### 9.6 Sign-up

```python
# accounts/forms.py
from django.contrib.auth.forms import UserCreationForm
from .models import User

class SignUpForm(UserCreationForm):
    class Meta(UserCreationForm.Meta):
        model = User
        fields = ("username", "first_name", "last_name", "email", "phone")
```

Use it like any ModelForm (section 8); after `form.save()`, log the user in with `django.contrib.auth.login(request, user)`. Do not let users pick their own `role`; set it in the admin.

### 9.7 Password reset by email

While developing, print emails in the terminal instead of sending them:

```python
EMAIL_BACKEND = "django.core.mail.backends.console.EmailBackend"
```

For real email, use an SMTP provider:

```python
EMAIL_BACKEND = "django.core.mail.backends.smtp.EmailBackend"
EMAIL_HOST = "smtp.gmail.com"
EMAIL_PORT = 587
EMAIL_USE_TLS = True
EMAIL_HOST_USER = config("EMAIL_USER")          # from .env (section 16)
EMAIL_HOST_PASSWORD = config("EMAIL_PASSWORD")  # an app password, not your normal one
```

## 10. Class-based views

Class-based views (CBVs) are ready-made views for common jobs: list, detail, create, update and delete. They need far less code than function views for standard pages; function views stay clearer for unusual logic.

### 10.1 The generic views

| View | Job | Default template |
| --- | --- | --- |
| TemplateView | show a template | you choose |
| ListView | list of objects, with paging | `school/student_list.html` |
| DetailView | one object | `school/student_detail.html` |
| CreateView | form that creates | `school/student_form.html` |
| UpdateView | form that edits | `school/student_form.html` |
| DeleteView | confirm, then delete | `school/student_confirm_delete.html` |
| FormView | any form | you choose |
| RedirectView | send elsewhere | none |

### 10.2 The student pages as CBVs

```python
# school/views.py
from django.contrib.auth.mixins import LoginRequiredMixin, PermissionRequiredMixin
from django.contrib.messages.views import SuccessMessageMixin
from django.db.models import Avg, Q
from django.urls import reverse_lazy
from django.views.generic import ListView, DetailView, CreateView, UpdateView, DeleteView
from .forms import StudentForm
from .models import Student


class StudentListView(LoginRequiredMixin, ListView):
    model = Student
    paginate_by = 20
    context_object_name = "students"

    def get_queryset(self):
        qs = super().get_queryset().select_related("classroom")
        q = self.request.GET.get("q")
        if q:
            qs = qs.filter(Q(first_name__icontains=q) | Q(last_name__icontains=q) | Q(adm_no__iexact=q))
        return qs


class StudentDetailView(LoginRequiredMixin, DetailView):
    model = Student
    slug_field = "adm_no"          # look up by admission number instead of id
    slug_url_kwarg = "adm_no"

    def get_context_data(self, **kwargs):
        ctx = super().get_context_data(**kwargs)
        marks = self.object.marks.select_related("subject")
        ctx["marks"] = marks
        ctx["mean"] = marks.aggregate(m=Avg("score"))["m"]
        return ctx


class StudentCreateView(LoginRequiredMixin, PermissionRequiredMixin, SuccessMessageMixin, CreateView):
    model = Student
    form_class = StudentForm
    permission_required = "school.add_student"
    success_message = "%(first_name)s was added."
    # after saving, Django redirects to the object's get_absolute_url()


class StudentUpdateView(LoginRequiredMixin, PermissionRequiredMixin, UpdateView):
    model = Student
    form_class = StudentForm
    permission_required = "school.change_student"
    slug_field = slug_url_kwarg = "adm_no"


class StudentDeleteView(LoginRequiredMixin, PermissionRequiredMixin, DeleteView):
    model = Student
    permission_required = "school.delete_student"
    slug_field = slug_url_kwarg = "adm_no"
    success_url = reverse_lazy("school:student_list")
```

Add this method to the `Student` model so Create and Update views know where to go after saving:

```python
from django.urls import reverse

class Student(models.Model):
    ...
    def get_absolute_url(self):
        return reverse("school:student", kwargs={"adm_no": self.adm_no})
```

### 10.3 URLs for CBVs

```python
# school/urls.py
urlpatterns = [
    path("", views.home, name="home"),
    path("students/", views.StudentListView.as_view(), name="student_list"),
    path("students/add/", views.StudentCreateView.as_view(), name="student_add"),
    path("students/<str:adm_no>/", views.StudentDetailView.as_view(), name="student"),
    path("students/<str:adm_no>/edit/", views.StudentUpdateView.as_view(), name="student_edit"),
    path("students/<str:adm_no>/delete/", views.StudentDeleteView.as_view(), name="student_delete"),
]
```

Put `students/add/` before `students/<str:adm_no>/`, or Django would treat “add” as an admission number.

### 10.4 Pagination in the template

```html
{% for s in students %}
  <tr><td><a href="{{ s.get_absolute_url }}">{{ s.adm_no }}</a></td><td>{{ s.full_name }}</td><td>{{ s.classroom|default:"-" }}</td></tr>
{% endfor %}

{% if is_paginated %}
  {% if page_obj.has_previous %}<a href="?page={{ page_obj.previous_page_number }}&q={{ request.GET.q }}">Previous</a>{% endif %}
  Page {{ page_obj.number }} of {{ paginator.num_pages }}
  {% if page_obj.has_next %}<a href="?page={{ page_obj.next_page_number }}&q={{ request.GET.q }}">Next</a>{% endif %}
{% endif %}
```

### 10.5 The delete confirmation template

```html
<!-- school/templates/school/student_confirm_delete.html -->
{% extends "base.html" %}
{% block content %}
<p>Delete {{ object.full_name }} and all their marks?</p>
<form method="post">{% csrf_token %}
  <button class="btn btn-danger">Yes, delete</button>
  <a href="{{ object.get_absolute_url }}">Cancel</a>
</form>
{% endblock %}
```

### 10.6 Methods you will override most

| Method or attribute | Use it to |
| --- | --- |
| `get_queryset()` | filter or optimise the objects shown |
| `get_context_data()` | add extra values to the template |
| `form_valid(form)` | do something before or after saving (e.g. set `form.instance.recorded_by = self.request.user`) |
| `get_success_url()` | choose where to go after saving |
| `template_name` | use a different template |
| `fields` / `form_class` | choose the form |

Mixins listed first take effect first, so always put `LoginRequiredMixin` at the left.

## 11. File uploads, media and file downloads

*Media* files are files users upload (photos, PDFs); Django saves them in `MEDIA_ROOT` and stores only their path in the database.

### 11.1 Setup

```
pip install pillow          # required for ImageField
```

```python
# config/settings.py
MEDIA_URL = "media/"
MEDIA_ROOT = BASE_DIR / "media"
```

```python
# config/urls.py: serve uploads while developing only
from django.conf import settings
from django.conf.urls.static import static

urlpatterns = [
    ...
] + static(settings.MEDIA_URL, document_root=settings.MEDIA_ROOT)
```

### 11.2 Fields for files

```python
# school/models.py
from django.core.validators import FileExtensionValidator

class Student(models.Model):
    ...
    photo = models.ImageField(upload_to="students/photos/", blank=True)


class Assignment(models.Model):
    subject = models.ForeignKey(Subject, on_delete=models.CASCADE)
    title = models.CharField(max_length=100)
    file = models.FileField(upload_to="assignments/%Y/%m/",
                            validators=[FileExtensionValidator(["pdf", "docx"])])
    uploaded_at = models.DateTimeField(auto_now_add=True)
```

`upload_to` sets the folder inside `MEDIA_ROOT`; `%Y/%m/` adds year and month folders. Run `makemigrations` and `migrate` after adding the fields.

### 11.3 Upload form and view

Add `"photo"` to `StudentForm.Meta.fields`, then pass `request.FILES` to the form:

```python
form = StudentForm(request.POST, request.FILES, instance=student)
```

The HTML form **must** have `enctype`, or no file is sent:

```html
<form method="post" enctype="multipart/form-data">
  {% csrf_token %}
  {{ form.as_div }}
  <button class="btn btn-primary">Save</button>
</form>
```

Class-based Create and Update views pass `request.FILES` automatically.

### 11.4 Showing uploaded files

```html
{% if student.photo %}
  <img src="{{ student.photo.url }}" alt="{{ student.full_name }}" width="120">
{% endif %}
<a href="{{ assignment.file.url }}">Download {{ assignment.title }}</a>
```

### 11.5 Limiting file size

```python
# school/forms.py
def clean_photo(self):
    photo = self.cleaned_data.get("photo")
    if photo and photo.size > 2 * 1024 * 1024:
        raise forms.ValidationError("Photo must be smaller than 2 MB.")
    return photo
```

Never trust the file name or extension alone. Do not let users upload HTML or scripts that the site would serve back to others.

### 11.6 Exporting a CSV for Excel

```python
# school/views.py
import csv
from django.http import HttpResponse

@login_required
def export_students(request):
    response = HttpResponse(content_type="text/csv")
    response["Content-Disposition"] = 'attachment; filename="students.csv"'
    writer = csv.writer(response)
    writer.writerow(["Adm No", "First name", "Last name", "Class", "Balance"])
    for s in Student.objects.select_related("classroom"):
        writer.writerow([s.adm_no, s.first_name, s.last_name, s.classroom or "", s.fees_balance])
    return response
```

For real Excel files, install `openpyxl` (`pip install openpyxl`); for PDF report cards, `reportlab` or `weasyprint`.

### 11.7 Importing learners from a CSV upload

```python
import csv, io
from django.db import transaction

class ImportForm(forms.Form):
    file = forms.FileField(validators=[FileExtensionValidator(["csv"])])

@permission_required("school.add_student")
def import_students(request):
    form = ImportForm(request.POST or None, request.FILES or None)
    if request.method == "POST" and form.is_valid():
        text = io.TextIOWrapper(form.cleaned_data["file"], encoding="utf-8-sig")
        rows = list(csv.DictReader(text))      # headings: adm_no,first_name,last_name,gender
        with transaction.atomic():
            for r in rows:
                Student.objects.update_or_create(adm_no=r["adm_no"].strip(), defaults={
                    "first_name": r["first_name"].strip(), "last_name": r["last_name"].strip(),
                    "gender": r["gender"].strip().upper()})
        messages.success(request, f"{len(rows)} learners imported.")
        return redirect("school:student_list")
    return render(request, "school/import.html", {"form": form})
```

`utf-8-sig` handles the hidden marker Excel adds to the start of CSV UTF-8 files.

### 11.8 Files on a live server

Django does not serve media files when `DEBUG = False`. Either configure the web server (Nginx) to serve the `media/` folder (section 17), or store files in cloud storage with `django-storages` (`pip install django-storages boto3`) and an S3-compatible bucket.

## 12. Using PostgreSQL or MySQL

SQLite is fine for learning, but live sites should use PostgreSQL (Django’s best-supported database) or MySQL. Changing database needs only a driver and a new `DATABASES` setting; your models and queries stay the same.

### 12.1 Install the database server

See section 2 of the SQL notes for installing PostgreSQL 18 or MySQL 8.4 on Windows, Linux and macOS.

### 12.2 Create a database and a user for the project

**PostgreSQL** (in `psql -U postgres`, or `sudo -u postgres psql` on Linux):

```sql
CREATE USER shule_user WITH PASSWORD 'Choose-A-Strong-One-1';
CREATE DATABASE shule_portal OWNER shule_user ENCODING 'UTF8';
```

**MySQL** (in `mysql -u root -p`):

```sql
CREATE DATABASE shule_portal CHARACTER SET utf8mb4 COLLATE utf8mb4_unicode_ci;
CREATE USER 'shule_user'@'localhost' IDENTIFIED BY 'Choose-A-Strong-One-1';
GRANT ALL PRIVILEGES ON shule_portal.* TO 'shule_user'@'localhost';
FLUSH PRIVILEGES;
```

### 12.3 Install the Python driver

```
pip install "psycopg[binary]"      # PostgreSQL (psycopg 3)
pip install mysqlclient            # MySQL (see section 2.6 for the Linux/macOS system packages)
pip install python-decouple        # read passwords from a .env file
```

### 12.4 Keep the password out of the code

Create `.env` next to `manage.py` (it is already in `.gitignore`):

```
DB_ENGINE=django.db.backends.postgresql
DB_NAME=shule_portal
DB_USER=shule_user
DB_PASSWORD=Choose-A-Strong-One-1
DB_HOST=localhost
DB_PORT=5432
```

```python
# config/settings.py
from decouple import config

DATABASES = {
    "default": {
        "ENGINE": config("DB_ENGINE", default="django.db.backends.sqlite3"),
        "NAME": config("DB_NAME", default=str(BASE_DIR / "db.sqlite3")),
        "USER": config("DB_USER", default=""),
        "PASSWORD": config("DB_PASSWORD", default=""),
        "HOST": config("DB_HOST", default=""),
        "PORT": config("DB_PORT", default=""),
        "CONN_MAX_AGE": 60,     # reuse connections for 60 seconds
    }
}
```

For MySQL set `DB_ENGINE=django.db.backends.mysql` and `DB_PORT=3306`, and add to the dictionary:

```python
"OPTIONS": {"charset": "utf8mb4", "init_command": "SET sql_mode='STRICT_TRANS_TABLES'"},
```

With psycopg 3, PostgreSQL can also use Django’s built-in connection pool (Django 5.1 and newer): `pip install "psycopg[binary,pool]"` and `"OPTIONS": {"pool": True}` (remove `CONN_MAX_AGE` when you do).

### 12.5 Create the tables

```
python manage.py migrate
python manage.py createsuperuser
python manage.py dbshell          # opens psql or mysql for this database
```

### 12.6 Moving existing data from SQLite

```
# 1. With the old SQLite settings still active
python manage.py dumpdata --natural-foreign --natural-primary -e contenttypes -e auth.permission --indent 2 > data.json

# 2. Switch .env to PostgreSQL or MySQL, then
python manage.py migrate
python manage.py loaddata data.json
```

### 12.7 Database-specific features

PostgreSQL unlocks extras in `django.contrib.postgres` (add it to INSTALLED\_APPS): `ArrayField`, full-text search (`SearchVector`, `SearchQuery`), trigram similarity for misspelt names, and more index types. Use them only if you are sure the project will stay on PostgreSQL.

### 12.8 Troubleshooting

| Error | Likely cause |
| --- | --- |
| `password authentication failed` | wrong password in `.env`, or the user was not created |
| `could not connect to server` / `Can't connect to MySQL server` | the database service is not running, or wrong host/port |
| `No module named 'psycopg'` / `'MySQLdb'` | driver not installed in the active virtual environment |
| `mysqlclient` fails to install | missing system packages (section 2.6) |
| `permission denied for schema public` (PostgreSQL 15+) | make the user the database owner, as in 12.2 |

## 13. Building APIs with Django REST Framework

An API sends data as JSON instead of HTML pages, so a mobile app, a JavaScript front end (React, Vue) or another system can use it. Django REST Framework (DRF) is the standard tool.

### 13.1 Install and configure

```
pip install djangorestframework django-filter
```

```python
# config/settings.py
INSTALLED_APPS += ["rest_framework", "django_filters"]

REST_FRAMEWORK = {
    "DEFAULT_PERMISSION_CLASSES": ["rest_framework.permissions.IsAuthenticated"],
    "DEFAULT_AUTHENTICATION_CLASSES": [
        "rest_framework.authentication.SessionAuthentication",
    ],
    "DEFAULT_PAGINATION_CLASS": "rest_framework.pagination.PageNumberPagination",
    "PAGE_SIZE": 20,
    "DEFAULT_FILTER_BACKENDS": [
        "django_filters.rest_framework.DjangoFilterBackend",
        "rest_framework.filters.SearchFilter",
        "rest_framework.filters.OrderingFilter",
    ],
}
```

### 13.2 Serializers: model to JSON and back

```python
# school/serializers.py
from rest_framework import serializers
from .models import Student, Mark, Subject


class MarkSerializer(serializers.ModelSerializer):
    subject_name = serializers.CharField(source="subject.name", read_only=True)

    class Meta:
        model = Mark
        fields = ["id", "student", "subject", "subject_name", "term", "year", "score"]


class StudentSerializer(serializers.ModelSerializer):
    classroom_name = serializers.CharField(source="classroom.name", read_only=True, default=None)
    marks = MarkSerializer(many=True, read_only=True)

    class Meta:
        model = Student
        fields = ["id", "adm_no", "first_name", "last_name", "gender",
                  "date_of_birth", "classroom", "classroom_name", "fees_balance", "marks"]
        read_only_fields = ["fees_balance"]

    def validate_adm_no(self, value):
        if not value.upper().startswith("ADM"):
            raise serializers.ValidationError("Admission numbers start with ADM.")
        return value.upper()
```

### 13.3 ViewSets and routers

```python
# school/api.py
from rest_framework import viewsets, permissions
from rest_framework.decorators import action
from rest_framework.response import Response
from django.db.models import Avg
from .models import Student, Mark
from .serializers import StudentSerializer, MarkSerializer


class StudentViewSet(viewsets.ModelViewSet):
    queryset = Student.objects.select_related("classroom").prefetch_related("marks__subject")
    serializer_class = StudentSerializer
    lookup_field = "adm_no"
    filterset_fields = ["gender", "classroom"]
    search_fields = ["first_name", "last_name", "adm_no"]
    ordering_fields = ["last_name", "fees_balance"]

    @action(detail=True)
    def summary(self, request, adm_no=None):
        student = self.get_object()
        mean = student.marks.aggregate(m=Avg("score"))["m"]
        return Response({"adm_no": student.adm_no, "mean": mean})


class MarkViewSet(viewsets.ModelViewSet):
    queryset = Mark.objects.select_related("subject", "student")
    serializer_class = MarkSerializer
    permission_classes = [permissions.DjangoModelPermissions]   # uses add/change/delete perms
    filterset_fields = ["subject", "term", "year", "student"]
```

```python
# config/urls.py
from rest_framework.routers import DefaultRouter
from school.api import StudentViewSet, MarkViewSet

router = DefaultRouter()
router.register("students", StudentViewSet)
router.register("marks", MarkViewSet)

urlpatterns += [
    path("api/", include(router.urls)),
    path("api-auth/", include("rest_framework.urls")),   # login for the browsable API
]
```

### 13.4 The endpoints you get

| Method and URL | Action |
| --- | --- |
| GET /api/students/ | list (paged, 20 per page) |
| GET /api/students/?gender=F&search=kamau&ordering=-fees\_balance | filter, search, sort |
| POST /api/students/ | create |
| GET /api/students/ADM001/ | one learner, with marks |
| PUT / PATCH /api/students/ADM001/ | replace / partly update |
| DELETE /api/students/ADM001/ | delete |
| GET /api/students/ADM001/summary/ | the custom action |

Open http://127.0.0.1:8000/api/ in a browser: DRF’s **browsable API** lets you try every endpoint after logging in.

### 13.5 Token login for mobile apps: JWT

```
pip install djangorestframework-simplejwt
```

```python
# config/settings.py
REST_FRAMEWORK["DEFAULT_AUTHENTICATION_CLASSES"] += [
    "rest_framework_simplejwt.authentication.JWTAuthentication",
]

# config/urls.py
from rest_framework_simplejwt.views import TokenObtainPairView, TokenRefreshView
urlpatterns += [
    path("api/token/", TokenObtainPairView.as_view()),
    path("api/token/refresh/", TokenRefreshView.as_view()),
]
```

```
# Get tokens
curl -X POST http://127.0.0.1:8000/api/token/ -H "Content-Type: application/json" -d "{\"username\": \"admin\", \"password\": \"yourpassword\"}"

# Use the access token
curl http://127.0.0.1:8000/api/students/ -H "Authorization: Bearer <access token>"
```

The access token expires after a few minutes; the app swaps the refresh token for a new one at `/api/token/refresh/`.

### 13.6 Letting a separate front end call the API: CORS

```
pip install django-cors-headers
```

```python
INSTALLED_APPS += ["corsheaders"]
MIDDLEWARE.insert(0, "corsheaders.middleware.CorsMiddleware")   # near the top
CORS_ALLOWED_ORIGINS = ["http://localhost:5173", "https://portal.example.ac.ke"]
```

### 13.7 Further API topics

- **Throttling**: limit requests per user with `DEFAULT_THROTTLE_CLASSES` and `DEFAULT_THROTTLE_RATES` (for example `"user": "1000/day"`).
- **Custom permissions**: subclass `permissions.BasePermission` and write `has_object_permission()` (for example, parents may only read their own child).
- **Documentation**: `pip install drf-spectacular` generates an OpenAPI schema and Swagger UI page.
- **Versioning**: put a version in the URL (`/api/v1/`) before other people depend on your API.

## 14. Testing

Automated tests check that the site still works after every change. Django runs each test against a fresh, empty test database, so tests never touch real data.

### 14.1 A first test

```python
# school/tests.py
from decimal import Decimal
from django.test import TestCase
from django.urls import reverse
from django.contrib.auth import get_user_model
from .models import ClassRoom, Student, Subject, Mark


class StudentModelTests(TestCase):
    @classmethod
    def setUpTestData(cls):          # runs once for the whole class
        cls.room = ClassRoom.objects.create(name="Grade 9 East", grade=9)
        cls.amani = Student.objects.create(adm_no="ADM001", first_name="Amani",
                                           last_name="Otieno", gender="M", classroom=cls.room)

    def test_full_name(self):
        self.assertEqual(self.amani.full_name, "Amani Otieno")

    def test_absolute_url(self):
        self.assertEqual(self.amani.get_absolute_url(), "/students/ADM001/")

    def test_mean_score(self):
        maths = Subject.objects.create(name="Mathematics")
        english = Subject.objects.create(name="English")
        Mark.objects.create(student=self.amani, subject=maths, term=1, year=2027, score=78)
        Mark.objects.create(student=self.amani, subject=english, term=1, year=2027, score=65)
        mean = self.amani.marks.aggregate(m=models.Avg("score"))["m"]
        self.assertEqual(mean, Decimal("71.5"))
```

Add `from django.db import models` at the top for `models.Avg`.

```
python manage.py test                 # all tests
python manage.py test school          # one app
python manage.py test school.tests.StudentModelTests.test_full_name   # one test
```

### 14.2 Testing views with the test client

```python
class StudentViewTests(TestCase):
    @classmethod
    def setUpTestData(cls):
        cls.user = get_user_model().objects.create_user("teacher1", password="pass12345")
        Student.objects.create(adm_no="ADM002", first_name="Wanjiru", last_name="Kamau", gender="F")

    def test_login_required(self):
        response = self.client.get(reverse("school:student_list"))
        self.assertEqual(response.status_code, 302)          # redirected to login

    def test_list_shows_students(self):
        self.client.login(username="teacher1", password="pass12345")
        response = self.client.get(reverse("school:student_list"))
        self.assertEqual(response.status_code, 200)
        self.assertContains(response, "Wanjiru")
        self.assertTemplateUsed(response, "school/student_list.html")

    def test_search(self):
        self.client.force_login(self.user)                   # faster than login()
        response = self.client.get(reverse("school:student_list"), {"q": "nobody"})
        self.assertNotContains(response, "Wanjiru")
```

### 14.3 Testing forms

```python
from .forms import StudentForm

class StudentFormTests(TestCase):
    def test_rejects_bad_admission_number(self):
        form = StudentForm(data={"adm_no": "123", "first_name": "A", "last_name": "B", "gender": "F"})
        self.assertFalse(form.is_valid())
        self.assertIn("adm_no", form.errors)

    def test_uppercases_admission_number(self):
        form = StudentForm(data={"adm_no": "adm050", "first_name": "A", "last_name": "B", "gender": "F"})
        self.assertTrue(form.is_valid())
        self.assertEqual(form.cleaned_data["adm_no"], "ADM050")
```

### 14.4 Testing the API

```python
from rest_framework.test import APITestCase

class StudentAPITests(APITestCase):
    def test_requires_login(self):
        response = self.client.get("/api/students/")
        self.assertEqual(response.status_code, 403)
```

With only session authentication configured, an anonymous request gets 403; with JWT added it gets 401.

### 14.5 Measuring coverage

```
pip install coverage
coverage run manage.py test
coverage report            # percentage of lines run by the tests
coverage html              # detailed report in htmlcov/index.html
```

### 14.6 Good testing habits

- Test behaviour that matters: permissions, calculations (means, positions, balances), validation and important pages.
- One idea per test, with a name that says what it checks.
- Use `setUpTestData` for data shared by a class of tests; it is much faster than `setUp`.
- Run the tests before every commit; later, run them automatically on GitHub with GitHub Actions.
- Optional tools: `factory_boy` for building test data, `pytest-django` for pytest-style tests.

## 15. Advanced topics

These tools handle work that does not fit a single view: reacting to events, running code on every request, scheduled jobs, caching and slow background work.

### 15.1 Signals: react when something happens

```python
# school/signals.py
from django.db.models.signals import post_save
from django.dispatch import receiver
from .models import Mark

@receiver(post_save, sender=Mark)
def mark_saved(sender, instance, created, **kwargs):
    if instance.score < 40:
        print(f"Alert: {instance.student} scored {instance.score} in {instance.subject}")
```

```python
# school/apps.py
class SchoolConfig(AppConfig):
    default_auto_field = "django.db.models.BigAutoField"
    name = "school"

    def ready(self):
        from . import signals   # noqa: connects the receivers
```

Common signals: `pre_save`, `post_save`, `pre_delete`, `post_delete`, `m2m_changed`, `user_logged_in`. Signals are not fired by `QuerySet.update()` or `bulk_create()`. Use them sparingly; code in a model method or view is easier to follow.

### 15.2 Middleware: code that runs on every request

```python
# school/middleware.py
import time, logging
logger = logging.getLogger(__name__)

class TimingMiddleware:
    def __init__(self, get_response):
        self.get_response = get_response

    def __call__(self, request):
        start = time.perf_counter()
        response = self.get_response(request)          # the view runs here
        ms = (time.perf_counter() - start) * 1000
        response["X-Page-Time-ms"] = f"{ms:.0f}"
        if ms > 500:
            logger.warning("Slow page %s took %.0f ms", request.path, ms)
        return response
```

Add `"school.middleware.TimingMiddleware"` to the `MIDDLEWARE` list in settings. Order matters: each request passes down the list and the response passes back up.

### 15.3 Custom management commands

```python
# school/management/__init__.py and school/management/commands/__init__.py: empty files
# school/management/commands/fee_reminders.py
from django.core.management.base import BaseCommand
from school.models import Student

class Command(BaseCommand):
    help = "List learners owing more than a given amount"

    def add_arguments(self, parser):
        parser.add_argument("--min", type=int, default=1000)

    def handle(self, *args, **opts):
        owing = Student.objects.filter(fees_balance__gt=opts["min"])
        for s in owing:
            self.stdout.write(f"{s.adm_no} {s.full_name}: KSh {s.fees_balance:,.2f}")
        self.stdout.write(self.style.SUCCESS(f"{owing.count()} learners"))
```

```
python manage.py fee_reminders --min 2000
```

Schedule it with cron on Linux (`0 7 * * 1 /path/venv/bin/python /path/manage.py fee_reminders`) or Task Scheduler on Windows.

### 15.4 Finding slow pages: Django Debug Toolbar

```
pip install django-debug-toolbar
```

```python
# config/settings.py (development only)
INSTALLED_APPS += ["debug_toolbar"]
MIDDLEWARE.insert(0, "debug_toolbar.middleware.DebugToolbarMiddleware")
INTERNAL_IPS = ["127.0.0.1"]

# config/urls.py
if settings.DEBUG:
    urlpatterns += [path("__debug__/", include("debug_toolbar.urls"))]
```

The toolbar’s SQL panel shows every query a page ran; dozens of similar queries mean you need `select_related` or `prefetch_related` (section 7.7).

### 15.5 Caching

```python
from django.views.decorators.cache import cache_page
from django.core.cache import cache

@cache_page(60 * 15)                      # cache the whole page for 15 minutes
def results_board(request): ...

def class_means():
    data = cache.get("class_means")
    if data is None:
        data = list(ClassRoom.objects.annotate(mean=Avg("students__marks__score")).values("name", "mean"))
        cache.set("class_means", data, timeout=600)
    return data
```

In templates: `{% load cache %}{% cache 600 sidebar %}...{% endcache %}`.

The default cache lives in each server process’s memory. For a live site use Redis (next).

### 15.6 Installing Redis

- **Linux**: `sudo apt install redis-server`, then `sudo systemctl enable --now redis-server`.
- **macOS**: `brew install redis`, then `brew services start redis`.
- **Windows**: Redis does not run natively. Use WSL (`wsl --install`, then the Linux steps inside Ubuntu) or Docker (`docker run -d -p 6379:6379 redis`).
- Test: `redis-cli ping` replies `PONG`.

```
pip install redis
```

```python
CACHES = {
    "default": {
        "BACKEND": "django.core.cache.backends.redis.RedisCache",
        "LOCATION": "redis://127.0.0.1:6379/1",
    }
}
```

### 15.7 Background tasks with Celery

Slow jobs (sending 800 SMS fee reminders, building PDF report cards) should not make the user wait. Celery runs them in a separate worker process.

```
pip install celery redis
```

```python
# config/celery.py
import os
from celery import Celery

os.environ.setdefault("DJANGO_SETTINGS_MODULE", "config.settings")
app = Celery("config")
app.config_from_object("django.conf:settings", namespace="CELERY")
app.autodiscover_tasks()
```

```python
# config/__init__.py
from .celery import app as celery_app
__all__ = ("celery_app",)

# config/settings.py
CELERY_BROKER_URL = "redis://127.0.0.1:6379/0"
```

```python
# school/tasks.py
from celery import shared_task
from .models import Student

@shared_task
def send_fee_reminders(min_balance=1000):
    for s in Student.objects.filter(fees_balance__gt=min_balance):
        ...   # call your SMS or email provider here
    return "done"
```

```python
# in a view: queue the job and return immediately
send_fee_reminders.delay(2000)
```

Start a worker in a second terminal: `celery -A config worker -l info` (on Windows add `--pool=solo`). Add `celery -A config beat` with `django-celery-beat` for repeating schedules.

Django 6.0 added a built-in **tasks framework** (`django.tasks`, the `@task` decorator) that defines tasks in a standard way; it still needs a separate backend and worker to run them, so Celery remains the most common choice today.

### 15.8 Async views

```python
import httpx      # pip install httpx

async def exchange_rate(request):
    async with httpx.AsyncClient() as client:
        r = await client.get("https://api.example.com/rates?base=KES")
    return JsonResponse(r.json())
```

Async views help when a page waits on slow outside services. They need an ASGI server (`pip install uvicorn`, then `uvicorn config.asgi:application`). For live updates such as chat, look at **Django Channels**.

### 15.9 Logging

```python
# config/settings.py
LOGGING = {
    "version": 1,
    "handlers": {"file": {"class": "logging.FileHandler", "filename": BASE_DIR / "shule.log"}},
    "root": {"handlers": ["file"], "level": "WARNING"},
}
```

Use `logger = logging.getLogger(__name__)` and `logger.warning(...)` instead of `print()` in code that runs on the server.

## 16. Security and settings

Django is secure by default, but a live site must turn off debug mode, keep secrets out of the code and switch on HTTPS settings. `python manage.py check --deploy` lists what is still missing.

### 16.1 Secrets and per-computer settings in `.env`

```
# .env (never commit this file)
SECRET_KEY=paste-a-long-random-value-here
DEBUG=False
ALLOWED_HOSTS=portal.example.ac.ke,www.portal.example.ac.ke
CSRF_TRUSTED_ORIGINS=https://portal.example.ac.ke
```

Make a new secret key:

```
python -c "from django.core.management.utils import get_random_secret_key; print(get_random_secret_key())"
```

```python
# config/settings.py
from decouple import config, Csv

SECRET_KEY = config("SECRET_KEY")
DEBUG = config("DEBUG", default=False, cast=bool)
ALLOWED_HOSTS = config("ALLOWED_HOSTS", default="localhost,127.0.0.1", cast=Csv())
CSRF_TRUSTED_ORIGINS = config("CSRF_TRUSTED_ORIGINS", default="", cast=Csv())
```

Keep a file `.env.example` in Git with the same names but no real values, so others know what to set.

### 16.2 Production security settings

```python
if not DEBUG:
    SECURE_SSL_REDIRECT = True               # send http:// to https://
    SESSION_COOKIE_SECURE = True             # cookies only over HTTPS
    CSRF_COOKIE_SECURE = True
    SECURE_HSTS_SECONDS = 31536000           # tell browsers: HTTPS only, for a year
    SECURE_HSTS_INCLUDE_SUBDOMAINS = True
    SECURE_PROXY_SSL_HEADER = ("HTTP_X_FORWARDED_PROTO", "https")   # behind Nginx or a host's proxy
    X_FRAME_OPTIONS = "DENY"
```

Start with a small `SECURE_HSTS_SECONDS` (such as 3600) and raise it once HTTPS works, because browsers remember it.

### 16.3 What Django protects against, and what you must still do

| Threat | Django’s protection | Your part |
| --- | --- | --- |
| SQL injection | ORM uses parameters | use `%s` parameters in raw SQL, never f-strings |
| Cross-site scripting (XSS) | templates escape output | avoid `safe` and `mark_safe` on user content |
| Cross-site request forgery (CSRF) | CSRF tokens | `{% csrf_token %}` in every POST form; never use GET to change data |
| Clickjacking | `X-Frame-Options` header | keep the middleware on |
| Weak passwords | password validators and hashing | keep `AUTH_PASSWORD_VALIDATORS`; never store plain passwords |
| Guessing logins | none built in | add rate limiting, for example `pip install django-axes` |
| Data exposure | permissions | check permissions in every view; list form fields explicitly |
| Old software | security releases | update Django regularly: `pip install -U django` |

Django 6.0 also added built-in **Content Security Policy** support, which limits where a page may load scripts from; it is a strong extra defence against XSS.

### 16.4 Other good practice

- Change the admin address from `admin/` to something less obvious.
- Give staff accounts strong passwords; consider two-factor login (`django-otp` or `django-allauth`).
- Back up the database and the `media/` folder (see section 16 of the SQL notes).
- Collect and show only the learner data the school needs, and restrict who can see it, as required by Kenya’s Data Protection Act, 2019.
- Never put real learners’ data on a test or demonstration site.

### 16.5 One settings file or several

For small projects, one `settings.py` driven by `.env` (as above) is enough. Larger projects often split settings into `config/settings/base.py`, `dev.py` and `prod.py`, and choose one with the `DJANGO_SETTINGS_MODULE` environment variable.

## 17. Deployment

To go live, the project runs under a production server (Gunicorn), behind a web server or host that handles HTTPS, with `DEBUG = False`, a real database and collected static files. Three routes are shown, from easiest to most control.

### 17.1 Checklist before any deployment

1. `pip freeze > requirements.txt` and commit it.
2. Settings read from `.env`: `SECRET_KEY`, `DEBUG=False`, `ALLOWED_HOSTS`, database (section 16).
3. Static files served by WhiteNoise (17.2).
4. `python manage.py check --deploy` shows no serious warnings.
5. Tests pass: `python manage.py test`.
6. Push the code to GitHub (a private repository if the code is not public).

### 17.2 Static files with WhiteNoise

```
pip install whitenoise
```

```python
# config/settings.py
MIDDLEWARE = [
    "django.middleware.security.SecurityMiddleware",
    "whitenoise.middleware.WhiteNoiseMiddleware",      # right after SecurityMiddleware
    ...
]
STATIC_ROOT = BASE_DIR / "staticfiles"
STORAGES = {
    "default": {"BACKEND": "django.core.files.storage.FileSystemStorage"},
    "staticfiles": {"BACKEND": "whitenoise.storage.CompressedManifestStaticFilesStorage"},
}
```

```
python manage.py collectstatic
```

### 17.3 Route A: PythonAnywhere (simplest, has a free plan)

1. Sign up at pythonanywhere.com and open a **Bash console**.
2. `git clone https://github.com/<you>/shule_portal.git`
3. `cd shule_portal`, then `python3.13 -m venv venv`, `source venv/bin/activate`, `pip install -r requirements.txt` (use a Python version PythonAnywhere offers, 3.12 or newer).
4. Create `.env` with `nano .env`; set `ALLOWED_HOSTS=<you>.pythonanywhere.com`.
5. `python manage.py migrate`, `python manage.py collectstatic`, `python manage.py createsuperuser`.
6. In the **Web** tab: *Add a new web app*, *Manual configuration*, same Python version. Set the virtualenv path to `/home/<you>/shule_portal/venv`.
7. Edit the **WSGI configuration file** so it points to your project:

```python
import os, sys
path = "/home/<you>/shule_portal"
if path not in sys.path:
    sys.path.append(path)
os.environ["DJANGO_SETTINGS_MODULE"] = "config.settings"
from django.core.wsgi import get_wsgi_application
application = get_wsgi_application()
```

8. In the **Static files** section, map `/static/` to `/home/<you>/shule_portal/staticfiles` and `/media/` to `/home/<you>/shule_portal/media`.
9. Click **Reload**. The site is at `https://<you>.pythonanywhere.com`.

To update later: `git pull`, `pip install -r requirements.txt`, `migrate`, `collectstatic`, then Reload.

### 17.4 Route B: your own Ubuntu server (VPS)

On a cloud server (for example from a local or international provider), logged in as a normal user with `sudo`:

```
# 1. System packages
sudo apt update && sudo apt upgrade -y
sudo apt install python3-venv python3-dev nginx postgresql postgresql-contrib git certbot python3-certbot-nginx

# 2. Database (as in section 12.2), then the code
git clone https://github.com/<you>/shule_portal.git ~/shule_portal
cd ~/shule_portal
python3 -m venv venv && source venv/bin/activate
pip install -r requirements.txt gunicorn "psycopg[binary]"
nano .env
python manage.py migrate && python manage.py collectstatic && python manage.py createsuperuser

# 3. Test Gunicorn by hand, then stop it with Ctrl+C
gunicorn config.wsgi:application --bind 127.0.0.1:8000
```

**Run Gunicorn as a service**: create `/etc/systemd/system/shule.service`:

```
[Unit]
Description=Shule Portal (Gunicorn)
After=network.target

[Service]
User=<your user>
WorkingDirectory=/home/<your user>/shule_portal
ExecStart=/home/<your user>/shule_portal/venv/bin/gunicorn --workers 3 --bind 127.0.0.1:8000 config.wsgi:application
Restart=always

[Install]
WantedBy=multi-user.target
```

```
sudo systemctl daemon-reload
sudo systemctl enable --now shule
sudo systemctl status shule
```

**Nginx in front**: create `/etc/nginx/sites-available/shule`:

```
server {
    listen 80;
    server_name portal.example.ac.ke;
    client_max_body_size 10M;

    location /static/ { alias /home/<your user>/shule_portal/staticfiles/; }
    location /media/  { alias /home/<your user>/shule_portal/media/; }

    location / {
        proxy_pass http://127.0.0.1:8000;
        proxy_set_header Host $host;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }
}
```

```
sudo ln -s /etc/nginx/sites-available/shule /etc/nginx/sites-enabled/
sudo nginx -t && sudo systemctl reload nginx
sudo certbot --nginx -d portal.example.ac.ke        # free HTTPS certificate from Let's Encrypt
sudo ufw allow OpenSSH && sudo ufw allow "Nginx Full" && sudo ufw enable   # firewall
```

Point the domain’s **A record** at the server’s IP address before running Certbot. If Nginx cannot read the files, give it access to your home folder: `chmod 755 /home/<your user>`.

### 17.5 Route C: platform services (Render, Railway, Fly.io and similar)

These build and run the app from your GitHub repository. Typical settings:

- **Build command**: `pip install -r requirements.txt && python manage.py collectstatic --noinput && python manage.py migrate`
- **Start command**: `gunicorn config.wsgi:application`
- **Environment variables**: the same names as your `.env`; most services provide a `DATABASE_URL` for their PostgreSQL. Read it with `pip install dj-database-url` and `DATABASES = {"default": dj_database_url.config()}`.
- Uploaded media files are lost when the service restarts; store them with `django-storages` (section 11.8).

Check each platform’s current free-plan limits before choosing; they change often.

### 17.6 Hosting on a Windows server

Gunicorn does not run on Windows. Use Waitress instead (`pip install waitress`, then `waitress-serve --port=8000 config.wsgi:application`), behind IIS or Nginx for Windows.

### 17.7 After going live

- Back up the database and media folder every day (SQL notes, section 16).
- Watch errors: set `ADMINS` to receive error emails, or use an error-tracking service such as Sentry (`pip install sentry-sdk`).
- Update packages monthly: `pip list --outdated`, then test before upgrading the live site.

## 18. Mini project and exercises

Build the complete Shule Portal in the six stages below; each stage uses one or two sections of these notes. Then try the exercises, which add a fees module and results ranking.

### 18.1 Project stages

- [ ] **Stage 1 (sections 2 to 6)**: project, `school` and `accounts` apps, custom user, the five models, admin site with sample data.
- [ ] **Stage 2 (sections 4, 5, 7, 10)**: base template with Bootstrap; home page; student list with search and paging; student detail with marks and mean.
- [ ] **Stage 3 (sections 8, 9)**: login and logout; add and edit learners; mark entry form; groups for Teachers and Bursar.
- [ ] **Stage 4 (sections 11, 12)**: learner photos; CSV import and export; switch to PostgreSQL.
- [ ] **Stage 5 (sections 13, 14)**: API for students and marks with JWT; tests for models, forms, views and the API.
- [ ] **Stage 6 (sections 15 to 17)**: caching, a fee-reminder command, security settings, deployment to PythonAnywhere or a VPS.

### 18.2 Exercises

1. Add a `Payment` model (student, amount, M-Pesa code, date paid, recorded by) and register it in the admin.
2. Make a “Classes” page listing each class with its number of learners, using one query.
3. Make a printable report card page for one learner and term, showing each subject, score, grade and the mean.
4. Make a results page that ranks all learners by their Term 1 mean, with positions (ties share a position).
5. Make a payment form that records a payment and reduces the learner’s balance safely.
6. Add an API endpoint for payments that only users in the Bursar group can use.
7. Write a test proving that recording a payment of 1,500 reduces a balance of 4,000 to 2,500.

- Answers

  **1. Payment model**

  ```python
  # school/models.py
  from django.conf import settings
  
  class Payment(models.Model):
      student = models.ForeignKey(Student, on_delete=models.PROTECT, related_name="payments")
      amount = models.DecimalField(max_digits=10, decimal_places=2,
                                   validators=[MinValueValidator(1)])
      mpesa_code = models.CharField(max_length=12, unique=True)
      paid_on = models.DateField()
      recorded_by = models.ForeignKey(settings.AUTH_USER_MODEL, on_delete=models.SET_NULL, null=True)
      created_at = models.DateTimeField(auto_now_add=True)
  
      def __str__(self):
          return f"{self.mpesa_code} {self.student.adm_no} KSh {self.amount}"
  
  # school/admin.py
  @admin.register(Payment)
  class PaymentAdmin(admin.ModelAdmin):
      list_display = ["mpesa_code", "student", "amount", "paid_on", "recorded_by"]
      search_fields = ["mpesa_code", "student__adm_no"]
      date_hierarchy = "paid_on"
  ```

  Then `makemigrations` and `migrate`.

  **2. Classes page**

  ```python
  class ClassListView(LoginRequiredMixin, ListView):
      template_name = "school/class_list.html"
      context_object_name = "classes"
      def get_queryset(self):
          return ClassRoom.objects.annotate(learners=Count("students")).order_by("grade", "name")
  ```

  In the template: `{% for c in classes %}{{ c.name }}: {{ c.learners }}{% endfor %}`.

  **3. Report card**

  ```python
  @login_required
  def report_card(request, adm_no, year, term):
      student = get_object_or_404(Student.objects.select_related("classroom"), adm_no=adm_no)
      marks = student.marks.filter(year=year, term=term).select_related("subject").order_by("subject__name")
      mean = marks.aggregate(m=Avg("score"))["m"]
      return render(request, "school/report_card.html",
                    {"student": student, "marks": marks, "mean": mean, "year": year, "term": term})
  ```

  ```python
  path("students/<str:adm_no>/report/<int:year>/<int:term>/", views.report_card, name="report_card"),
  ```

  In the template, use the `grade` filter from section 5.7 and add `<button onclick="window.print()">Print</button>`.

  **4. Ranking with positions**

  ```python
  from django.db.models import Avg, F, Window
  from django.db.models.functions import Rank
  
  ranked = (Student.objects
            .filter(marks__year=2027, marks__term=1)
            .annotate(mean=Avg("marks__score"))
            .annotate(position=Window(expression=Rank(), order_by=F("mean").desc()))
            .order_by("position"))
  ```

  With the SQL notes’ sample data this gives Neema 1, Wanjiru 2, Amani 3, Faith 4, Halima 5, Kevin 6. `Rank` gives tied learners the same position.

  **5. Safe payment form**

  ```python
  class PaymentForm(forms.ModelForm):
      class Meta:
          model = Payment
          fields = ["student", "amount", "mpesa_code", "paid_on"]
          widgets = {"paid_on": forms.DateInput(attrs={"type": "date"})}
  
  @permission_required("school.add_payment", raise_exception=True)
  def record_payment(request):
      form = PaymentForm(request.POST or None)
      if request.method == "POST" and form.is_valid():
          with transaction.atomic():
              payment = form.save(commit=False)
              payment.recorded_by = request.user
              payment.save()
              Student.objects.filter(pk=payment.student_id).update(
                  fees_balance=F("fees_balance") - payment.amount)
          messages.success(request, f"KSh {payment.amount:,.2f} recorded for {payment.student.full_name}.")
          return redirect("school:record_payment")
      return render(request, "school/payment_form.html", {"form": form})
  ```

  `transaction.atomic()` keeps the payment and the balance change together; `F()` lets the database do the subtraction, so two clerks saving at once cannot lose an update.

  **6. Bursar-only API**

  ```python
  from rest_framework.permissions import BasePermission
  
  class IsBursar(BasePermission):
      def has_permission(self, request, view):
          return request.user.is_authenticated and request.user.groups.filter(name="Bursar").exists()
  
  class PaymentViewSet(viewsets.ModelViewSet):
      queryset = Payment.objects.select_related("student")
      serializer_class = PaymentSerializer          # a ModelSerializer with the Payment fields
      permission_classes = [IsBursar]
  
      def perform_create(self, serializer):
          with transaction.atomic():
              payment = serializer.save(recorded_by=self.request.user)
              Student.objects.filter(pk=payment.student_id).update(
                  fees_balance=F("fees_balance") - payment.amount)
  
  router.register("payments", PaymentViewSet)
  ```

  **7. Test**

  ```python
  class PaymentTests(TestCase):
      def test_payment_reduces_balance(self):
          user = get_user_model().objects.create_user("bursar", password="pass12345")
          user.user_permissions.add(Permission.objects.get(codename="add_payment"))
          kevin = Student.objects.create(adm_no="ADM004", first_name="Kevin",
                                         last_name="Kiprotich", gender="M", fees_balance=4000)
          self.client.force_login(user)
          self.client.post(reverse("school:record_payment"), {
              "student": kevin.pk, "amount": "1500", "mpesa_code": "SAB12CD34E", "paid_on": "2027-01-12"})
          kevin.refresh_from_db()
          self.assertEqual(kevin.fees_balance, Decimal("2500"))
  ```

  Import `Permission` from `django.contrib.auth.models`.

### 18.3 Where to go next

- The official tutorial and documentation: docs.djangoproject.com (choose your version in the bottom corner).
- *Django for Beginners* and *Django for APIs* by William S. Vincent; *Two Scoops of Django* for good practice.
- Build a second project on your own, such as a library system or a school timetable, using the SQL notes’ library design (exercise 16).
