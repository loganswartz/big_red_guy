import { useApiMutation } from "../../Client";
import { WishlistItem } from "../../Types/Api";

export interface ReorderWishlistItemInput {
  id: number | string;
  index?: number;
}

export default function useReorderWishlistItem(
  id: string | number,
  index?: number,
) {
  return useApiMutation<ReorderWishlistItemInput, WishlistItem>({
    path: `/me/wishlist_items/${id}/reorder/${index}`,
    method: "PUT",
  });
}
