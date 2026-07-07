// Lv4-Lv7: variables, blocks/scope, if/else, while, break/continue.
// Sums the odd numbers below 20 that are not multiples of 3, then adjusts by
// a scoped shadowed variable. Exercises nested control flow and short-circuit.
int main() {
  int sum = 0;
  int i = 0;
  while (i < 20) {
    i = i + 1;
    if (i % 2 == 0) continue;   // skip evens
    if (i % 3 == 0) continue;   // skip multiples of 3
    sum = sum + i;
    if (sum > 100) break;
  }
  {
    int sum = 7;                // shadows outer `sum` within this block
    if (sum == 7) sum = sum + 1;
    else sum = 0;
  }
  return sum % 256;             // keep result within an 8-bit exit code
}
