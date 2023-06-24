import { birthdayPresent } from "./test2";
import { Book, Chocolate, Gift } from "./types";

function cataGift<T>(
  fBook: (book: Book) => T,
  fChocolate: (chocolate: Chocolate) => T,
  fWrapped: (inner: T, style: string) => T,
  fBox: (inner: T) => T,
  fCard: (inner: T, message: string) => T,
  gift: Gift,
): T {
  let recurse = (gift: Gift) =>
    cataGift(
      fBook,
      fChocolate,
      fWrapped,
      fBox,
      fCard,
      gift,
    );

  switch (gift.kind) {
    case "Book":
      return fBook(gift.value);
    case "Chocolate":
      return fChocolate(gift.value);
    case "Wrapped": {
      let inner = recurse(gift.value);
      return fWrapped(inner, gift.style);
    }
    case "Boxed": {
      let inner = recurse(gift.value);
      return fBox(inner);
    }
    case "WithACard": {
      let inner = recurse(gift.value);
      return fCard(inner, gift.message);
    }
  }
}

let totalCost = (gift: Gift): number => {
  function fBook(book: Book): number {
    return book.price;
  }

  function fChocolate(chocolate: Chocolate): number {
    return chocolate.price;
  }

  function fWrapped(inner: number, style: string): number {
    return inner + 0.5;
  }

  function fBox(inner: number): number {
    return inner + 1;
  }

  function fCard(inner: number, message: string): number {
    return inner + 2;
  }
  return cataGift(fBook, fChocolate, fWrapped, fBox, fCard, gift);
};

let cost = totalCost(birthdayPresent);

console.log(`total cost : ${cost}`);
