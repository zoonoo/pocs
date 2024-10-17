object Factorial:
  def factorial(n: Int): Int =
    def recurse(n: Int, acc: Int): Int =
      if (n <= 0) return acc;
      return recurse(n-1, n*acc)
    recurse(n, 1)



  def test(): Unit =
    println(factorial(1).toString)
    println(factorial(2).toString)
    println(factorial(3).toString)
    println(factorial(4).toString)
    println(factorial(5).toString)
    println(factorial(6).toString)

