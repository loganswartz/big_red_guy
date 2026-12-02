import { ChatIcon, DeleteIcon, ExternalLinkIcon } from "@chakra-ui/icons";
import {
  HStack,
  Link,
  useToast,
  IconButton,
  Text,
  Popover,
  PopoverTrigger,
  PopoverContent,
  PopoverArrow,
  PopoverBody,
  Box,
  VStack,
} from "@chakra-ui/react";
import EditButton from "../../Components/EditButton";
import useDeleteWishlistItem from "../../Global/Api/Mutations/Wishlists/useDeleteWishlistItem";
import useEditWishlistItem, {
  EditWishlistItemInput,
} from "../../Global/Api/Mutations/Wishlists/useEditWishlistItem";
import useCurrentUser from "../../Global/Api/Queries/useCurrentUser";
import { Fulfillment, WishlistItem } from "../../Global/Api/Types/Api";
import useModalState from "../../Global/Helpers/ModalHelper";
import WishlistItemModal from "./Components/WishlistItemModal";
import FulfillItemButton from "./Components/FulfillItemButton";
import FlexButton from "../../Components/FlexButton";
import ConfirmationModal from "./Components/ConfirmDeleteModal";

export default function WishlistListItemBody(props: WishlistListItemBodyProps) {
  const { item, fulfillments, refetch, fulfillmentsRefetch } = props;

  const [editModalOpen, editModel] = useModalState();
  const [deleteModalOpen, deleteModal] = useModalState();
  const { data: me } = useCurrentUser();
  const { mutateAsync: editItem } = useEditWishlistItem(item.id);
  const { mutateAsync: deleteItem } = useDeleteWishlistItem(item.id);
  const toast = useToast();

  const canEdit = me?.id === item.owner_id;

  async function onEdit(data: EditWishlistItemInput) {
    try {
      await editItem({ data });
      refetch?.();
      toast({
        description: `Successfully updated "${item.name}"!`,
      });
    } catch (e: any) {
      toast({
        status: "error",
        title: "Failed to update item.",
        description: e.toString(),
      });
    }
  }

  async function onDelete() {
    try {
      await deleteItem({});
      refetch?.();
      toast({
        description: `Successfully deleted "${item.name}"!`,
      });
    } catch (e: any) {
      toast({
        status: "error",
        title: "Failed to delete item.",
        description: e.toString(),
      });
    }
  }

  const needed = item.quantity;
  const qtyFulfilled = (fulfillments ?? []).reduce(
    (sum, entry) => sum + entry.quantity,
    0,
  );
  // finished if there's a set quantity needed AND that amount has been fulfilled
  // items with no quantity means there is no upper limit
  const isFullyFulfilled = needed && qtyFulfilled >= needed;

  return (
    <>
      <VStack spacing={1} flexGrow={1} alignItems="center">
        <Box maxWidth="fit-content">
          {item.url ? (
            <Link
              href={item.url}
              isExternal
              overflowWrap="anywhere"
              userSelect="text"
            >
              {item.name} <ExternalLinkIcon />
            </Link>
          ) : (
            <Text overflowWrap="anywhere">{item.name}</Text>
          )}
        </Box>
        <HStack spacing={1} justifyContent="center">
          {item.notes ? (
            <Popover>
              <PopoverTrigger>
                <FlexButton title="Notes" icon={<ChatIcon />} />
              </PopoverTrigger>
              <PopoverContent>
                <PopoverArrow />
                <PopoverBody whiteSpace="pre-wrap">{item.notes}</PopoverBody>
              </PopoverContent>
            </Popover>
          ) : null}
          {canEdit ? (
            <>
              <EditButton onClick={editModel.open} />
              <IconButton
                aria-label={`Delete ${item.name}`}
                icon={<DeleteIcon />}
                onClick={deleteModal.open}
              />
            </>
          ) : !isFullyFulfilled ? (
            <FulfillItemButton item={item} refetch={fulfillmentsRefetch} />
          ) : null}
        </HStack>
      </VStack>
      <WishlistItemModal
        open={editModalOpen}
        setOpen={editModel.set}
        title="Edit Item"
        submitName="Save"
        initialValues={item}
        onSubmit={onEdit}
      />
      <ConfirmationModal
        open={deleteModalOpen}
        setOpen={deleteModal.set}
        title="Delete item?"
        onConfirm={onDelete}
      >
        Are you sure you want to delete "{item.name}"?
      </ConfirmationModal>
    </>
  );
}

interface WishlistListItemBodyProps {
  item: WishlistItem;
  fulfillments?: Fulfillment[];
  refetch?: () => void;
  fulfillmentsRefetch?: () => void;
}
