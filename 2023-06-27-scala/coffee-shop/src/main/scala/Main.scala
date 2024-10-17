@main def Main: Unit = {
  runExample("Fibonacci")(Fibonacci.test())
  runExample("Option")(Option.test())
  runExample("List")(List.test())
  println("Bye.")
}

def logger(n: Int): ((String) => Unit) = {
  return (txt: String) => {
    println(Console.MAGENTA + " " * n + txt + Console.RESET)
  }
}

private def runExample(name: String)(f: => Unit): Unit = {
  logger(0)(s"1. $name : ")
  f
  println()
}
