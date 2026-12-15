# Example 104: Complete Kora Master Showcase (All-in-One Reference Project)

This reference project demonstrates **every Clean Architecture file type**, **every scalar/collection variable type**, **every language construct**, and **every Kora VS Code file icon** inside one unified, compiler-verified workspace.

## Project Architecture & File Types Covered

| Layer / File | File Icon Type | Concepts Demonstrated |
| :--- | :--- | :--- |
| `kora.toml` | Config | Package manifest, server port, dependencies |
| `enums/account_role.enum.kora` | Enum | Pure unit enums & Algebraic Data Types (`OrderLifecycle`) |
| `models/account.model.kora` | Model | All scalar types (`Int8`..`Int64`, `UInt`..`UInt64`, `Float32`/`64`, `Decimal`, `Bool`, `Char`, `String`) & decorators (`@id`, `@unique`, `@index`, `@required`, `@email`, `@min`, `@max`, `@default`) |
| `entities/order.entity.kora` | Entity | `@table("orders")` relational ORM entity separation |
| `dto/create_order.dto.kora` | DTO | API request/response DTOs serialized to `kebab-case` |
| `interfaces/order_repository.interface.kora` | Interface | Polymorphic contract with `Option<T>` and `Result<T, E>` |
| `repositories/order.repository.kora` | Repository | `implements`, `public`/`private`/`readonly` fields, single-null `null` |
| `validators/order.validator.kora` | Validator | Explicit input validation without silent defaults |
| `middleware/auth.middleware.kora` | Middleware | Bearer token guard, `match` over `Option`, null-coalescing `??` |
| `events/order_completed.event.kora` | Event | Immutable domain event payload |
| `services/showcase.service.kora` | Service | `const`, `let`, `var`, Hindley-Milner inference, `while`, `for..in`, `match`, `try/catch/finally`, `Vector`, `Set`, `Map`, `Trie`, `LRUCache`, Constructor DI (`init`) |
| `controllers/order.controller.kora` | Controller | Multi-service DI orchestration |
| `routes/api.routes.kora` | Routes | Endpoint mounting layer |
| `seeders/demo.seeder.kora` | Seeder | Idempotent initial data seeding |
| `utils/format_helpers.kr` | Kora `.kr` | First-class `.kr` short file extension |
| `tests/master_unit.test.kora` | Test | Deterministic unit test suite with `teardown()` |
| `tests/master_load.test.kora` | Test | Stress/load simulation suite with `teardown()` |
| `main.kora` | Entrypoint | Complete DI bootstrap and execution |

## Verify Every File

```bash
for f in $(find examples/104_complete_kora_master_showcase -name "*.kora" -o -name "*.kr"); do
  kora check "$f"
done
```
