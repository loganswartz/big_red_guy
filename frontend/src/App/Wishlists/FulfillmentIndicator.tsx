import { CheckCircleIcon } from "@chakra-ui/icons";
import { Tag, ListIcon, VStack } from "@chakra-ui/react";
import useCurrentUser from "../../Global/Api/Queries/useCurrentUser";
import { Fulfillment, WishlistItem } from "../../Global/Api/Types/Api";
import useModalState from "../../Global/Helpers/ModalHelper";
import DashedCircleIcon from "../../Components/DashedCircleIcon";
import ViewFulfillmentsModal from "./Components/ViewFulfillmentsModal";

export default function FulfillmentIndicator(props: FulfillmentIndicatorProps) {
  const { item, fulfillments, fulfillmentsRefetch } = props;

  const [fulfillmentModalOpen, fulfillmentModal] = useModalState();
  const { data: me } = useCurrentUser();

  const canEdit = me?.id === item.owner_id;
  const censored = canEdit;
  const needed = item.quantity;
  const qtyFulfilled = (fulfillments ?? []).reduce(
    (sum, entry) => sum + entry.quantity,
    0,
  );
  // finished if there's a set quantity needed AND that amount has been fulfilled
  // items with no quantity means there is no upper limit
  const isFullyFulfilled = needed && qtyFulfilled >= needed;

  function getTagColor() {
    if (isFullyFulfilled) {
      return "green";
    } else if (qtyFulfilled > 0) {
      return "yellow";
    } else {
      return "red";
    }
  }

  return (
    <>
      <VStack alignItems="center" spacing={1} minWidth="4em">
        <ListIcon
          {...(isFullyFulfilled
            ? {
                as: CheckCircleIcon,
                color: "green.500",
              }
            : {
                color: "gray.500",
                as: DashedCircleIcon,
              })}
          m={0}
        />
        <Tag
          borderRadius="full"
          colorScheme={getTagColor()}
          minWidth="max-content"
          userSelect="none"
          cursor={censored ? undefined : "pointer"}
          onClick={censored ? undefined : fulfillmentModal.open}
        >
          {censored ? "?" : qtyFulfilled} / {needed ?? "∞"}
        </Tag>
      </VStack>
      <ViewFulfillmentsModal
        open={fulfillmentModalOpen}
        setOpen={fulfillmentModal.set}
        item={item}
        refetch={fulfillmentsRefetch}
      />
    </>
  );
}

interface FulfillmentIndicatorProps {
  item: WishlistItem;
  fulfillments?: Fulfillment[];
  refetch?: () => void;
  fulfillmentsRefetch?: () => void;
}
