// Lv9: 1-D and multi-dimensional arrays, partial/nested initializers, global
// arrays, and array parameters (pointer decay). Performs a bubble sort on a
// local array and sums a 2-D constant array through a helper that receives the
// array by reference.
const int ROWS = 3;

int grid[3][3] = {{1, 2, 3}, {4, 5}, {7}}; // -> {{1,2,3},{4,5,0},{7,0,0}}

int sum_row(int row[], int n) {
  int s = 0;
  int i = 0;
  while (i < n) {
    s = s + row[i];
    i = i + 1;
  }
  return s;
}

int main() {
  int a[5] = {5, 3, 4, 1, 2};
  // Bubble sort.
  int i = 0;
  while (i < 5) {
    int j = 0;
    while (j < 4 - i) {
      if (a[j] > a[j + 1]) {
        int t = a[j];
        a[j] = a[j + 1];
        a[j + 1] = t;
      }
      j = j + 1;
    }
    i = i + 1;
  }
  // Now a == {1,2,3,4,5}; print it.
  i = 0;
  while (i < 5) {
    putint(a[i]);
    putch(32);
    i = i + 1;
  }
  putch(10);

  // Sum each row of the global grid via an array parameter.
  int total = 0;
  int r = 0;
  while (r < ROWS) {
    total = total + sum_row(grid[r], 3);
  r = r + 1;
  }
  // grid sum = 6 + 9 + 7 = 22; a[2] = 3; result = 25
  return total + a[2];
}
