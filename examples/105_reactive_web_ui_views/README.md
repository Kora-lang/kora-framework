# Example 105: Reactive Web UI Views (`*.view.kora`, `*.page.kora`, `*.component.kora`, `*.layout.kora`)

**Category**: Full-Stack Reactive Web UI
**Difficulty**: Beginner

Demonstrates Kora's native, zero-JS-boilerplate reactive frontend files with instant DOM updates driven by `state` variables, two-way `@bind` inputs, `@click` actions, `@if` conditionals, `@for` list rendering, reusable `<Component />` tags, `@layout(...)`, **automatic file-system dynamic routing (`pages/items/[id].page.kora` -> `/items/:id` with live `{{id}}`)**, strict CSP (`script-src 'self'`), and Clean Architecture `E5005` enforcement.

## Routes Included

- `/` -> `views/dashboard.view.kora` (live reactive counter + two-way `@bind` inputs + `@if` threshold)
- `/tasks` -> `pages/tasks.page.kora` (reactive `@for` task list with `tasks.push(...)` and `tasks.clear()`)
- `/items/:id` -> `pages/items/[id].page.kora` (automatic dynamic route extracting `{{id}}` directly from the URL, e.g. `/items/42` or `/items/kora-pro`)

## Run Live in Browser

```bash
kora check examples/105_reactive_web_ui_views
kora fmt examples/105_reactive_web_ui_views --check
KORA_PORT=8085 kora run examples/105_reactive_web_ui_views
```
