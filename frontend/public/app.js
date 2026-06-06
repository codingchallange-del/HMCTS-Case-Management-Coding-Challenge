const state = {
  tasks: [],
  filter: "all"
};

const elements = {
  createForm: document.getElementById("create-form"),
  title: document.getElementById("title"),
  description: document.getElementById("description"),
  dueAt: document.getElementById("due_at"),
  list: document.getElementById("task-list"),
  statusLine: document.getElementById("status-line"),
  template: document.getElementById("task-template"),
  filters: document.getElementById("filters")
};

function setStatus(message) {
  elements.statusLine.textContent = message;
}

function formatDate(iso) {
  if (!iso) return "n/a";
  const d = new Date(iso);
  if (Number.isNaN(d.getTime())) return "invalid date";
  return new Intl.DateTimeFormat(undefined, {
    dateStyle: "medium",
    timeStyle: "short"
  }).format(d);
}

function statusLabel(status) {
  if (status === "in_progress") return "In Progress";
  if (status === "done") return "Done";
  return "Todo";
}

function currentTasks() {
  if (state.filter === "all") return state.tasks;
  return state.tasks.filter((t) => t.status === state.filter);
}

async function api(path, options = {}) {
  const response = await fetch(`/api${path}`, {
    headers: {
      "content-type": "application/json",
      ...(options.headers || {})
    },
    ...options
  });

  if (response.status === 204) return null;

  const body = await response.json().catch(() => ({}));
  if (!response.ok) {
    const message = body?.message || body?.error || `Request failed (${response.status})`;
    throw new Error(message);
  }
  return body;
}

function render() {
  const tasks = currentTasks();
  elements.list.innerHTML = "";

  if (tasks.length === 0) {
    setStatus("No tasks to display.");
    return;
  }

  setStatus(`${tasks.length} task${tasks.length === 1 ? "" : "s"} shown.`);

  for (const task of tasks) {
    const node = elements.template.content.firstElementChild.cloneNode(true);
    node.querySelector(".task-title").textContent = task.title;

    const statusEl = node.querySelector(".task-status");
    statusEl.textContent = statusLabel(task.status);
    statusEl.classList.add(task.status);

    node.querySelector(".task-desc").textContent = task.description || "No description";
    node.querySelector(".task-due").textContent = `Due: ${formatDate(task.due_at)}`;
    node.querySelector(".task-updated").textContent = `Updated: ${formatDate(task.updated_at)}`;

    const select = node.querySelector(".status-select");
    select.value = task.status;
    select.addEventListener("change", async (e) => {
      const status = e.target.value;
      try {
        await api(`/tasks/${task.id}`, {
          method: "PATCH",
          body: JSON.stringify({ status })
        });
        await loadTasks();
      } catch (error) {
        setStatus(`Update failed: ${error.message}`);
        e.target.value = task.status;
      }
    });

    node.querySelector(".delete-btn").addEventListener("click", async () => {
      if (!window.confirm("Delete this task?")) return;
      try {
        await api(`/tasks/${task.id}`, { method: "DELETE" });
        await loadTasks();
      } catch (error) {
        setStatus(`Delete failed: ${error.message}`);
      }
    });

    elements.list.appendChild(node);
  }
}

async function loadTasks() {
  setStatus("Loading tasks...");
  try {
    state.tasks = await api("/tasks");
    render();
  } catch (error) {
    state.tasks = [];
    elements.list.innerHTML = "";
    setStatus(`Could not load tasks: ${error.message}`);
  }
}

function toIsoFromLocal(value) {
  const date = new Date(value);
  if (Number.isNaN(date.getTime())) return null;
  return date.toISOString();
}

elements.createForm.addEventListener("submit", async (event) => {
  event.preventDefault();

  const dueIso = toIsoFromLocal(elements.dueAt.value);
  if (!dueIso) {
    setStatus("Invalid due date/time.");
    return;
  }

  const payload = {
    title: elements.title.value.trim(),
    description: elements.description.value.trim() || null,
    due_at: dueIso
  };

  try {
    await api("/tasks", {
      method: "POST",
      body: JSON.stringify(payload)
    });
    elements.createForm.reset();
    setStatus("Task created.");
    await loadTasks();
  } catch (error) {
    setStatus(`Create failed: ${error.message}`);
  }
});

elements.filters.addEventListener("click", (event) => {
  const btn = event.target.closest("button[data-filter]");
  if (!btn) return;
  state.filter = btn.dataset.filter;

  for (const b of elements.filters.querySelectorAll("button")) {
    b.classList.toggle("active", b === btn);
  }
  render();
});

loadTasks();
