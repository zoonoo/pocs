object Currying:
  def curry[A, B, C](f: (A, B) => C): A => (B => C) =
    return (a: A) => (b: B) => f(a, b)

  def uncurry[A, B, C](f: A => B => C): (A, B) => C =
  	return (a: A, b: B) => {
      f(a)(b)
    } 

  def compose[A, B, C](f: B => C, g: A => B): A => C = (a: A) => f(g(a))

  def test(): Unit =
    val gt = new Function2[Int, Int, Boolean] {
      def apply(a: Int, b: Int): Boolean = a > b
    }

    /*
    println(gt(7, 3).toString)
    println(gt(2, 3).toString)
    println(gt(3, 3).toString)
    */ 
    var curried = curry(gt)
    var gt3 = curried(3)
    println(gt3(5).toString)

    var uncurried = uncurry(curried)
    println(uncurried(3, 5).toString)
