// Lv1-Lv3: constants, unary/arithmetic/relational/logical expressions,
// operator precedence, octal and hexadecimal literals.
int main() {
  int a = 0xF;        // 15
  int b = 017;        // octal 15
  int c = -a + b * 2; // -15 + 30 = 15
  int d = !(c - 15);  // !0 = 1
  int e = c > 10 && d;// 1 && 1 = 1
  return c + d * 2 + e;// 15 + 2 + 1 = 18
}
