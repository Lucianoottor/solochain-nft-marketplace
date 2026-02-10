#![cfg(feature = "runtime-benchmarks")]

use super::*;

#[allow(unused)]
use crate::pallet::Pallet as NftMarketplace;
use crate::pallet::{Collections, Products, NextTokenId};
use crate::types::{NFTStatus, TokenIdOf, BalanceFor, CurrencyFor, NftOf, CollectionOf};
use frame_system::pallet_prelude::{AccountIdFor};
use frame_support::traits::Currency;
use frame_support::sp_runtime::DispatchError;
use frame_support::BoundedVec;


use frame_benchmarking::v2::*;
use frame_system::RawOrigin;

#[benchmarks]
mod benchmarks {
	use super::*;

	#[benchmark]
	fn create_collection() {
		let caller: T::AccountId = whitelisted_caller();
		let product_type: <T as pallet::Config>::ProductTypeId = 1u32.into();

		#[extrinsic_call]
		create_collection(RawOrigin::Signed(caller.clone()), product_type);

		assert!(Collections::<T>::contains_key(&product_type));
	}

	#[benchmark]
	fn mint() {
		let caller: T::AccountId = whitelisted_caller();
		let product_type: <T as pallet::Config>::ProductTypeId = 1u32.into();
		
		let price: BalanceFor<T> = 100u32.into();
		
		let error = NftMarketplace::<T>::create_collection(
			RawOrigin::Signed(caller.clone()).into(), 
			product_type
		);

		let token_id: TokenIdOf<T> = NextTokenId::<T>::get();

		#[extrinsic_call]
		mint(RawOrigin::Signed(caller.clone()), product_type, price);

		assert!(Products::<T>::contains_key(&token_id));
	}

	#[benchmark]
	fn sell() -> Result<(), BenchmarkError> {
		let caller: T::AccountId = whitelisted_caller();
		let product_type: <T as pallet::Config>::ProductTypeId = 1u32.into();
		let price: BalanceFor<T> = 100u32.into();
		
		// 1. Setup the collection
		NftMarketplace::<T>::create_collection(
			RawOrigin::Signed(caller.clone()).into(), 
			product_type
		)?;

		// 2. Mint the token
		let token_id: TokenIdOf<T> = NextTokenId::<T>::get();
		NftMarketplace::<T>::mint(
			RawOrigin::Signed(caller.clone()).into(), 
			product_type, 
			price
		)?;

		// 3. MANDATORY: The NFT must be in 'Sold' status for sell() to work
		// We manually mutate the storage to prepare the state for the extrinsic
		Products::<T>::mutate(token_id, |maybe_nft| {
			if let Some(nft) = maybe_nft {
				nft.status = NFTStatus::Sold;
				// Ensure the caller is the owner
				nft.owner = caller.clone();
			}
		});
		
		// Ensure it's NOT in AvailableItems before the call
		AvailableItems::<T>::remove(&product_type, &token_id);

		#[extrinsic_call]
		sell(RawOrigin::Signed(caller.clone()), token_id, price);

		// 4. Verify the state changes
		let nft = Products::<T>::get(&token_id).ok_or("NFT missing after sell")?;
		assert_eq!(nft.status, NFTStatus::Available);
		assert_eq!(nft.price, price);
		assert!(AvailableItems::<T>::contains_key(&product_type, &token_id));

		Ok(())
	}

	#[benchmark]
	fn buy() -> Result<(), BenchmarkError> {

		let seller: T::AccountId = account("seller", 0, 0);
		let buyer: T::AccountId = whitelisted_caller();
		let product_type: <T as pallet::Config>::ProductTypeId = 1u32.into();
		let price: BalanceFor<T> = 500u32.into();
		let initial_balance = price * 10u32.into();
		
		let collection_details = CollectionOf::<T> {
                owner: seller.clone(),
                deposit: price,
                items_count: BoundedVec::default(),
                is_frozen: false,
            };

		let new_nft = NftOf::<T> {
                issuer: seller.clone(),
                owner: seller.clone(), 
                product_type: product_type.clone(),
                original_price: price,
                price: price, 
                freeze_account: seller.clone(),
                status: NFTStatus::Available,
            };

		let mut new_balance =
			<CurrencyFor<T> as Currency<AccountIdFor<T>>>::total_balance(&collection_details.owner);
		new_balance += <CurrencyFor<T> as Currency<AccountIdFor<T>>>::minimum_balance();
		new_balance += new_nft.price;
		let _ = <CurrencyFor<T> as Currency<AccountIdFor<T>>>::make_free_balance_be(
			&buyer,
			new_balance,
		);
		let _ = <CurrencyFor<T> as Currency<AccountIdFor<T>>>::make_free_balance_be(
			&seller,
			new_balance,
		);
		NftMarketplace::<T>::create_collection(
			RawOrigin::Signed(seller.clone()).into(), 
			product_type
		)?;

		NftMarketplace::<T>::mint(
			RawOrigin::Signed(seller.clone()).into(), 
			product_type, 
			price
		)?;
		
		let token_id: TokenIdOf<T> = NextTokenId::<T>::get() - 1u32.into();

		#[extrinsic_call]
		buy(RawOrigin::Signed(buyer.clone()), token_id);

		let nft = Products::<T>::get(&token_id).unwrap();
		assert_eq!(nft.owner, buyer);
		assert_eq!(nft.status, NFTStatus::Sold);
		assert!(!AvailableItems::<T>::contains_key(&product_type, &token_id));

		Ok(())
	}

	#[benchmark]
	fn burn() -> Result<(), BenchmarkError> {
		let caller: T::AccountId = account("caller", 0, 0);
		let product_type: <T as pallet::Config>::ProductTypeId = 1u32.into();
		let price: BalanceFor<T> = 500u32.into();
		let initial_balance = price * 10u32.into();
		
		let collection_details = CollectionOf::<T> {
                owner: caller.clone(),
                deposit: price,
                items_count: BoundedVec::default(),
                is_frozen: false,
            };

		let new_nft = NftOf::<T> {
                issuer: caller.clone(),
                owner: caller.clone(), 
                product_type: product_type.clone(),
                original_price: price,
                price: price, 
                freeze_account: caller.clone(),
                status: NFTStatus::Available,
            };

		let mut new_balance =
			<CurrencyFor<T> as Currency<AccountIdFor<T>>>::total_balance(&collection_details.owner);
		new_balance += <CurrencyFor<T> as Currency<AccountIdFor<T>>>::minimum_balance();
		new_balance += new_nft.price;
		let _ = <CurrencyFor<T> as Currency<AccountIdFor<T>>>::make_free_balance_be(
			&caller,
			new_balance,
		);

		NftMarketplace::<T>::create_collection(
			RawOrigin::Signed(caller.clone()).into(), 
			product_type
		)?;

		NftMarketplace::<T>::mint(
			RawOrigin::Signed(caller.clone()).into(), 
			product_type, 
			price
		)?;
		
		let token_id: TokenIdOf<T> = NextTokenId::<T>::get() - 1u32.into();

		#[extrinsic_call]
		burn(RawOrigin::Signed(caller.clone()), token_id);
		assert!(Products::<T>::get(token_id).is_none());
		assert!(!AvailableItems::<T>::contains_key(&product_type, &token_id));

		Ok(())
	}

	impl_benchmark_test_suite!(NftMarketplace, crate::mock::new_test_ext(), crate::mock::Test);
}