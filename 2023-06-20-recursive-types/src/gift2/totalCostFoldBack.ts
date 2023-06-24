import { Gift } from "../gift1/types";
import { birthdayPresent } from "../gift1/test2";

let totalCostFoldBack = (gift: Gift): number => {
  let costSoFar = 0;
  let recurse = (gift: Gift, acc: number): number => {
    switch (gift.kind) {
      case "Book":
        return acc + gift.value.price;
      case "Chocolate":
        return acc + gift.value.price;
      case "Wrapped": {
        let newAcc = acc + 0.5;
        return recurse(gift.value, newAcc);
      }
      case "Boxed": {
        let newAcc = acc + 1;
        return recurse(gift.value, newAcc);
        // return totalCostUsingAcc(gift.value, acc + 1) ˚
      }
      case "WithACard": {
        let newAcc = acc + 2;
        return recurse(gift.value, newAcc);
        // return totalCostUsingAcc(gift.value, acc + 2);
      }
    }
  };
  return recurse(gift, costSoFar);
};

console.log(totalCostFoldBack(birthdayPresent));
