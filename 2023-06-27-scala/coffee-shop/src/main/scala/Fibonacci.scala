object Fibonacci:
  def fibonacci(n: Int): Int =
    def recurse(n: Int): Int =
      if (n <= 0) return -1;
      else if (n == 1) return 0
      else if (n == 2) return 1
      return recurse(n-1) + recurse(n-2)
    recurse(n)


  def test(): Unit =
    println(fibonacci(1).toString)
    println(fibonacci(2).toString)
    println(fibonacci(3).toString)
    println(fibonacci(4).toString)
    println(fibonacci(5).toString)
    println(fibonacci(6).toString)
