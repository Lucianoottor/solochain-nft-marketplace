use codec::{Decode, Encode, MaxEncodedLen};
use scale_info::TypeInfo;
use crate::Config;
use frame_support::{BoundedVec, DebugNoBound, sp_runtime::traits::BlockNumber, traits::{Currency, Get}};
use frame_system::pallet_prelude::{AccountIdFor};



pub type TokenIdOf<T, I = ()> = <T as Config<I>>::TokenId;
pub type CurrencyFor<T, I = ()> = pallet_balances::Pallet<T, I>;
pub type BalanceFor<T, I = ()> = <CurrencyFor<T, I> as Currency<AccountIdFor<T>>>::Balance;
pub type MomentFor<T> = <T as pallet_timestamp::Config>::Moment;
pub type MetadataOf<T, I = ()> = BoundedVec<u8, <T as Config<I>>::StringLimit>;

pub(super) type NftOf<T, I = ()> = NFT<
    AccountIdFor<T>,
    BalanceFor<T, I>,
    NFTStatus,
    <T as Config<I>>::ProductTypeId,
>;

pub(super) type CollectionOf<T, I = ()> = CollectionDetails<
    AccountIdFor<T>,
    BalanceFor<T, I>,
    TokenIdOf<T, I>,
    <T as Config<I>>::CollectionLimit,
>;

#[derive(Encode, Decode, TypeInfo, MaxEncodedLen, Eq, PartialEq, Clone, Debug)]
pub struct NftMetadata<METADATA> {
    pub data: METADATA,
}

#[derive(Encode, Decode, TypeInfo, MaxEncodedLen, Eq, PartialEq, Debug)]
pub enum NFTStatus {
    Available, // when token is open to sale
    Sold, // when token is sold to a new owner
    Frozen, // when token is frozen
    Scanned, // when token is scanned for usage
    Redeemed, // when token is redeemed for a service
}

impl Default for NFTStatus {
    fn default() -> Self {
        NFTStatus::Available
    }
}

#[derive(Encode, Decode, TypeInfo, MaxEncodedLen, Eq, PartialEq)]
pub struct NFT <ACCOUNT, BALANCE, STATUS, PRODUCT_TYPE> {
    // Who issues the nft
    pub issuer: ACCOUNT,
    // Actual owner of nft
    pub owner: ACCOUNT,
    // NFT type (example, tickets for Bring me the Horizon concert)
    pub product_type: PRODUCT_TYPE,
    // Issued price in the mint
    pub original_price: BALANCE,
    // Actual price
    pub price: BALANCE, 
    // Account to freeze the nft
    pub freeze_account: ACCOUNT,
    // Status of the nft
    pub status: STATUS,
}

#[derive(Encode, Decode, TypeInfo, MaxEncodedLen, Eq, PartialEq)]
pub struct CollectionDetails<ACCOUNT, BALANCE, TOKEN, MAX_SIZE: Get<u32>> {
    pub owner: ACCOUNT,
    pub deposit: BALANCE,
    pub items_count: BoundedVec<TOKEN, MAX_SIZE>,
    pub is_frozen: bool,
}



