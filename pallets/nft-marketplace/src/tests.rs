use crate::{mock::*, Error, types::NFTStatus, pallet::*};
use frame_support::{assert_noop, assert_ok, traits::Currency};

#[test]
fn create_collection_works() {
	new_test_ext().execute_with(|| {
		let product_type = 1u32;
		let caller = 1u64;
		
		// Success: Create a new collection
		assert_ok!(NftMarketplace::create_collection(RuntimeOrigin::signed(caller), product_type));
		
		// Error: Cannot create the same collection twice
		assert_noop!(
			NftMarketplace::create_collection(RuntimeOrigin::signed(caller), product_type),
			Error::<Test>::CollectionAlreadyExists
		);
	});
}