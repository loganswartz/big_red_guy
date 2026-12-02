import {
  Card,
  CardBody,
  CardFooter,
  CardHeader,
  Center,
  CircularProgress,
  Divider,
  Heading,
  HStack,
} from "@chakra-ui/react";
import { useParams } from "react-router-dom";
import useWishlist from "../../Global/Api/Queries/Wishlists/useWishlist";
import Loading from "../../Components/Loading";
import EditWishlistButton from "./Components/EditWishlistButton";
import AddWishlistItemButton from "./Components/AddWishlistItemButton";
import WishlistItemsCollection from "./WishlistItemsCollection";
import useWishlistItems from "../../Global/Api/Queries/Wishlists/useWishlistItems";

export default function ViewWishlist() {
  const { id = "" } = useParams<{ id: string }>();

  const { data: wishlist, isInitialLoading: wishlistLoading } = useWishlist(id);
  const { data: items, isInitialLoading: itemsLoading } = useWishlistItems(id);

  if (wishlistLoading) {
    return <Loading />;
  } else if (!wishlist) {
    return <>Wishlist not found.</>;
  }

  return (
    <Card minWidth="min(var(--chakra-sizes-xl), 100%)">
      <CardHeader>
        <Center>
          <HStack spacing={2}>
            <Heading>{wishlist.name}</Heading>
            <EditWishlistButton list={wishlist} variant="icon" />
          </HStack>
        </Center>
      </CardHeader>
      <Divider />
      {itemsLoading ? (
        <CardBody>
          <Center>
            <CircularProgress isIndeterminate />
          </Center>
        </CardBody>
      ) : (
        <>
          <CardBody>
            <WishlistItemsCollection items={items ?? []} />
          </CardBody>
          <CardFooter justifyContent="center">
            <AddWishlistItemButton listId={wishlist.id} />
          </CardFooter>
        </>
      )}
    </Card>
  );
}
