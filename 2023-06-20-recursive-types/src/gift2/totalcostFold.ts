import { Gift } from "../gift1/types";

// fold : top down iterative approach
// enables tail recursion?
let totalCostUsingAcc = (gift: Gift, acc: number): number => {
  switch (gift.kind) {
    case "Book":
      return acc + gift.value.price;
    case "Chocolate":
      return acc + gift.value.price;
    case "Wrapped": {
      return totalCostUsingAcc(gift.value, acc + 0.5);
    }
    case "Boxed": {
      return totalCostUsingAcc(gift.value, acc + 1);
    }
    case "WithACard": {
      return totalCostUsingAcc(gift.value, acc + 2);
    }
  }
};

// cata : bottom up recursive approach
// implemented in test3.ts

// foldBack: bottom up recursive approach
