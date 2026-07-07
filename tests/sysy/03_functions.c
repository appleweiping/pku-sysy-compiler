// Lv8: function definition and calls (including recursion), a global variable,
// and the SysY I/O library. Computes the 10th Fibonacci number two ways and
// prints intermediate results.
int calls;            // global call counter

int fib(int n) {
  calls = calls + 1;
  if (n < 2) return n;
  return fib(n - 1) + fib(n - 2);
}

int fib_iter(int n) {
  int a = 0;
  int b = 1;
  int i = 0;
  while (i < n) {
    int t = a + b;
    a = b;
    b = t;
    i = i + 1;
  }
  return a;
}

int main() {
  int n = 10;
  int r1 = fib(n);
  int r2 = fib_iter(n);
  putint(r1);         // 55
  putch(32);          // space
  putint(r2);         // 55
  putch(10);          // newline
  if (r1 == r2) return r1;
  return -1;
}
