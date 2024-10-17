sealed trait List[+A]
case object Nil extends List[Nothing]
case class Cons[+A](head: A, tail: List[A]) extends List[A]

object List {
  def sum(ints: List[Int]): Int = ints match {
    case Nil         => 0
    case Cons(x, xs) => x + sum(xs)
  }

  def test(): Unit = {
    val l = Cons[Int](1, Nil)
    println(l.toString)
    println(List.sum(l))
    println("Hello, world")
    val xs : List[Int] = Cons[Int](1, Cons(2, Cons(3, Cons(4, Nil))))
    val xs1 = dropWhile(xs)((x: Int) => x < 4)
    println(xs1)
  }
}
def dropWhile[A](as: List[A])(f: A => Boolean): List[A] =
  as match {
    case Cons(h, t) if f(h) => dropWhile(t)(f)
    case _                  => as
  }
