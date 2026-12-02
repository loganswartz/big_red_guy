import { useCallback, useEffect, useState } from "react";
import { Center, List, ListItem } from "@chakra-ui/react";
import update from "immutability-helper";
import WishlistListItem from "./WishlistListItem";
import { WishlistItem } from "../../Global/Api/Types/Api";
import { GroupedFulfillments } from "../../Global/Helpers/FulfillmentHelpers";

interface WishlistItemsCollectionProps {
  items: WishlistItem[];
  fulfillments?: GroupedFulfillments;
  refetch?: () => void;
  fulfillmentsRefetch?: () => void;
}

export default function WishlistItemsCollection(
  props: WishlistItemsCollectionProps,
) {
  const { items, fulfillments, refetch, fulfillmentsRefetch } = props;

  const sorted =
    items?.sort((a, b) =>
      a.index === b.index ? 0 : a.index < b.index ? -1 : 1,
    ) ?? [];

  const [rows, setRows] = useState(sorted);
  useEffect(() => {
    setRows(sorted);
  }, [items]);

  const moveCard = useCallback((dragIndex: number, hoverIndex: number) => {
    setRows((prevCards) =>
      update(prevCards, {
        $splice: [
          [dragIndex, 1],
          [hoverIndex, 0, prevCards?.[dragIndex] as WishlistItem],
        ],
      }),
    );
  }, []);

  const renderCard = useCallback((item: WishlistItem, index: number) => {
    return (
      <WishlistListItem
        item={item}
        fulfillments={fulfillments?.[item.id]}
        fulfillmentsRefetch={fulfillmentsRefetch}
        refetch={refetch}
        moveCard={moveCard}
        index={index}
        key={item.id}
      />
    );
  }, []);

  return (
    <List spacing={2}>
      {!rows?.length ? (
        <ListItem>
          <Center>
            <i>You don't have any items in this list yet.</i>
          </Center>
        </ListItem>
      ) : (
        rows?.map((item, index) => renderCard(item, index))
      )}
    </List>
  );
}
