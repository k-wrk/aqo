# 1.2 Hello, World!

Now that Aqo is installed, let's write and run your first Aqo program. By tradition, we'll start by printing a greeting to the terminal — and we'll use Aqo's pipe operator to get a taste of the language right away.

## Creating Your First File

Aqo source files always use the `.aq` extension. Create a new directory for your learning projects and create a file named `hello.aq`:

```bash
mkdir aqo_projects
cd aqo_projects
```

Open `hello.aq` and write the following code:

```rust
fn greet(name: string) -> string {
    return "Hello from " + name + "!";
}

fn main() {
    "Aqo" |> greet |> println;
}
```

## Running the Program

You can compile and run `hello.aq` in a single step using `aqo run`:

```bash
aqo run hello.aq
```

You should see:

```text
Hello from Aqo!
```

## Building a Standalone Native Binary

When you want to distribute your program or run it repeatedly without recompiling, use `aqo build`:

```bash
aqo build hello.aq -o hello
./hello
```

`aqo build` produces a single, self-contained native executable (`./hello`) with no runtime interpreter or virtual machine required.

## Anatomy of an Aqo Program

Let's break down every piece of `hello.aq`:

1. **`fn main()`** — Every executable Aqo program starts at the `main` function. It takes no parameters and returns `unit` (nothing).
2. **`fn greet(name: string) -> string`** — A function that takes one parameter `name` of type `string` and explicitly declares its return type `-> string`.
3. **`return "Hello from " + name + "!";`** — Aqo requires an explicit `return` statement whenever a function returns a value. Statements end with a semicolon `;`.
4. **`"Aqo" |> greet |> println;`** — The pipe operator `|>` passes the value on the left as the first argument to the function on the right. This line is equivalent to `println(greet("Aqo"));`.
5. **`println`** — A built-in function from the Prelude (automatically available in every file without an `import`) that prints a `string` followed by a newline.

!!! note "What happens if you forget `return`?"
    In Aqo, omitting `return` in a function with a declared return type (like `-> string`) is a compile-time error. Aqo deliberately avoids implicit last-expression returns so control flow is always obvious at a glance.

---

Previous: **[1.1 Installation](ch01-01-installation.md)** · Next: **[1.3 Tooling Overview](ch01-03-tooling.md)**
