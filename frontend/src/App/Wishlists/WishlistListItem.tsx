import {
  HStack,
  Flex,
  VStack,
  ListItem,
  useColorModeValue,
} from "@chakra-ui/react";
import { Fulfillment, WishlistItem } from "../../Global/Api/Types/Api";
import FulfillmentIndicator from "./FulfillmentIndicator";
import WishlistListItemBody from "./WishlistListItemBody";
import { DragHandleIcon } from "@chakra-ui/icons";
import { useDrag, useDrop } from "react-dnd";
import type { XYCoord } from "react-dnd";
import type { Identifier } from "dnd-core";
import { useRef } from "react";
import { DragTypes } from "./DragTypes";
import useReorderWishlistItem from "../../Global/Api/Mutations/Wishlists/useReorderWishlistItem";
import useCurrentUser from "../../Global/Api/Queries/useCurrentUser";

interface DragItem {
  index: number;
  id: string;
  type: string;
}

export default function WishlistListItem(props: WishlistListItemProps) {
  const { item, fulfillments, refetch, fulfillmentsRefetch, moveCard, index } =
    props;

  const { mutateAsync: reorderItem } = useReorderWishlistItem(item.id, index);
  const { data: user } = useCurrentUser();
  const isOwnCard = item.owner_id === user?.id;

  const ref = useRef<HTMLLIElement>(null);
  const [{ handlerId }, drop] = useDrop<
    DragItem,
    void,
    { handlerId: Identifier | null }
  >({
    accept: DragTypes.WISHLIST_ITEM,
    collect(monitor) {
      return {
        handlerId: monitor.getHandlerId(),
      };
    },
    drop(dragItem) {
      reorderItem({ data: { id: dragItem.id, index } }).then(refetch);
    },
    hover(item: DragItem, monitor) {
      if (!ref.current) {
        return;
      }
      const dragIndex = item.index;
      const hoverIndex = index;

      // Don't replace items with themselves
      if (dragIndex === hoverIndex) {
        return;
      }

      // Determine rectangle on screen
      const hoverBoundingRect = ref.current?.getBoundingClientRect();

      // Get vertical middle
      const hoverMiddleY =
        (hoverBoundingRect.bottom - hoverBoundingRect.top) / 2;

      // Determine mouse position
      const clientOffset = monitor.getClientOffset();

      // Get pixels to the top
      const hoverClientY = (clientOffset as XYCoord).y - hoverBoundingRect.top;

      // Only perform the move when the mouse has crossed half of the items height
      // When dragging downwards, only move when the cursor is below 50%
      // When dragging upwards, only move when the cursor is above 50%

      // Dragging downwards
      if (dragIndex < hoverIndex && hoverClientY < hoverMiddleY) {
        return;
      }

      // Dragging upwards
      if (dragIndex > hoverIndex && hoverClientY > hoverMiddleY) {
        return;
      }

      // Time to actually perform the action
      moveCard(dragIndex, hoverIndex);

      // Note: we're mutating the monitor item here!
      // Generally it's better to avoid mutations,
      // but it's good here for the sake of performance
      // to avoid expensive index searches.
      item.index = hoverIndex;
    },
  });

  const [{ isDragging }, drag] = useDrag({
    type: DragTypes.WISHLIST_ITEM,
    item: () => {
      return { id: item.id, index };
    },
    collect: (monitor: any) => ({
      isDragging: monitor.isDragging(),
    }),
    canDrag: () => isOwnCard,
  });

  const opacity = isDragging ? 0 : 1;
  drag(drop(ref));

  const itemBg = useColorModeValue("gray.100", "gray.600");
  return (
    <ListItem
      ref={ref}
      p={2}
      borderRadius={4}
      background={itemBg}
      opacity={opacity}
      data-handler-id={handlerId}
    >
      <Flex alignItems="center" flexGrow={1}>
        <HStack spacing={2} flexGrow={1}>
          <FulfillmentIndicator
            item={item}
            fulfillments={fulfillments}
            fulfillmentsRefetch={fulfillmentsRefetch}
          />
          <WishlistListItemBody
            item={item}
            fulfillments={fulfillments}
            refetch={refetch}
            fulfillmentsRefetch={fulfillmentsRefetch}
          />
          <VStack alignItems="center" spacing={1}>
            {isOwnCard ? <DragHandleIcon color="gray.500" /> : null}
          </VStack>
        </HStack>
      </Flex>
    </ListItem>
  );
}

interface WishlistListItemProps {
  item: WishlistItem;
  fulfillments?: Fulfillment[];
  refetch?: () => void;
  fulfillmentsRefetch?: () => void;
  moveCard: (dragIndex: number, hoverIndex: number) => void;
  index: number;
}
