## 📊 Visualizing the Custom State-Space Logic

While your code is structurally sized like Pascal's Triangle, it does **not** perform standard addition ($1 + 1 = 2$). Instead, it operates using a **Binary Cellular Automaton Rule** (identical to the odd/even parity rules that generate a **Sierpiński Gasket fractal**).

### The Cellular Matching Rule:

* If adjacent parents are **identical** (`1 and 1` OR `0 and 0`), the child becomes `0`.
* If adjacent parents are **different** (`1 and 0` OR `0 and 1`), the child becomes `1`.

### Layer Generation Matrix (`height = 5`):

The boundaries of every row are hardcoded to `1`. The inner elements are evaluated by scanning the row immediately above using a sliding two-pointer window (`xy` and `xy + 1`).

```text
Row 0:                 1
                     /   \
Row 1:              1     1
                   /   \ /   \
Row 2:            1     0     1          ◄── (1 == 1) Match triggers Child '0'
                 /   \ /   \ /   \
Row 3:          1     1     1     1      ◄── (1 != 0) and (0 != 1) trigger Children '1'
               /   \ /   \ /   \ /   \
Row 4:        1     0     0     0     1    ◄── All internal parent pairs match (1==1, 1==1)

```

---

## 🛠️ Step-by-Step Code Execution Mechanics

### 1. Pre-Allocation Phase

```rust
let mut pascal_triangle = Vec::with_capacity(height);
let mut row = Vec::with_capacity(height);

```

Calling `Vec::with_capacity(height)` locks down a maximum block of contiguous memory out on the system heap. When elements are appended via `.push()`, the operating system never needs to reallocate or move the array addresses to grow the capacity, keeping operations at an optimal $O(1)$ constant runtime profile.

### 2. Base Seeding

```rust
row.push(1);
pascal_triangle.push(row.clone());

row.push(1);
pascal_triangle.push(row.clone());

```

The algorithm manually initializes the first two rows to seed the execution path. Because `row` is a mutable structure on the stack managing heap addresses, `.clone()` is called to capture a literal value snapshot of `[1]` and `[1, 1]` to push into the main matrix storage.

### 3. The Sliding Convolution Loop

For every row from index `2` up to the designated `height`:

```rust
row.clear();
row.push(1); // Set left flank bound

```

* **`.clear()`**: Instead of destroying the vector and allocating a new one, `.clear()` truncates the vector length back to `0` while keeping the underlying heap memory allocation alive.
* **The Flank**: The code forces the left edge of the triangle layer to always start with a high state (`1`).

```rust
for xy in 0..(xx - 1) {
    num_one = *pascal_triangle.get(xx - 1).unwrap().get(xy).unwrap();
    num_two = *pascal_triangle.get(xx - 1).unwrap().get(xy + 1).unwrap();
    
    if (num_one == 1 && num_two == 1) || (num_one == 0 && num_two == 0) {
        row.push(0);
    } else {
        row.push(1)
    }
}

```

* **Coordinate Targeting**: The loop targets the row immediately above (`xx - 1`).
* **Sliding Pointers**: `xy` reads the left parent, while `xy + 1` simultaneously reads the right parent. The asterisk (`*`) dereferences the wrapper type to pull out raw `i32` integers.
* **State Assessment**: The conditional expression compares the two numbers. If they match, a `0` is pushed into the working row; otherwise, a `1` is appended.

```rust
row.push(1); // Set right flank bound
pascal_triangle.push(row.clone());

```

Finally, the right flank is capped with a `1`, and the fully generated layer snapshot is deep-copied into the global nested tracking matrix (`pascal_triangle`).