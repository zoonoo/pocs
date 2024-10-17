sealed trait Option[+A]
case class Some[+A](get: A) extends Option[A]
case object None extends Option[Nothing]

object Option {
  def test(): Unit = {
    val metrics = Seq(1.2, 1.5, 1.8)
    println(mean(metrics))
  }

}

def mean(xs: Seq[Double]): Option[Double] =
  if (xs.isEmpty) None
  else Some(xs.sum / xs.length)
end mean
