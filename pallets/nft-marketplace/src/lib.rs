#![cfg_attr(not(feature = "std"), no_std)]

pub use pallet::*;

#[cfg(test)]
mod mock;

#[cfg(test)]
mod tests;

#[cfg(feature = "runtime-benchmarks")]
mod benchmarking;
pub mod weights;
pub mod types;
pub use weights::{SubstrateWeight, WeightInfo};

#[frame_support::pallet]
pub mod pallet {

    use crate::types::{NFTStatus, TokenIdOf};

    use super::*;
    use super::types::*;

    use frame_support::{Blake2_128Concat, dispatch::DispatchResult, traits::{Currency, ExistenceRequirement, tokens::Preservation}};
    #[allow(unused_imports)]
    use frame_support::{
        BoundedVec,
        Parameter,
        sp_runtime::{
            codec::{Codec, DecodeWithMemTracking, HasCompact, MaxEncodedLen},
            scale_info::TypeInfo,
            sp_std::fmt::Debug,
            traits::{AtLeast32BitUnsigned, CheckedAdd, MaybeSerializeDeserialize, Member, One, StaticLookup, Zero, Saturating},
        },
        storage::types::{OptionQuery, StorageDoubleMap, StorageMap, StorageValue, ValueQuery},
        traits::{Hooks, IsType, ReservableCurrency, tokens::BalanceStatus, Get},
        weights::Weight,
        ensure, Twox64Concat,
    };
    use frame_system::pallet_prelude::{OriginFor, ensure_signed, AccountIdFor, BlockNumberFor};

    #[pallet::pallet]
    pub struct Pallet<T, I = ()>(_);

    #[pallet::config]
    pub trait Config<I: 'static = ()>: pallet_balances::Config<I> + pallet_timestamp::Config + pallet_nfts::Config + frame_system::Config {
        #[allow(deprecated)]
            type RuntimeEvent: From<Event<Self, I>> + IsType<<Self as frame_system::Config>::RuntimeEvent>;
            type TokenId: Parameter + Member + AtLeast32BitUnsigned + Codec + HasCompact<Type: DecodeWithMemTracking> + Default + Copy + MaybeSerializeDeserialize + Debug + MaxEncodedLen + TypeInfo + One;
            type ProductTypeId: Parameter + Member + AtLeast32BitUnsigned + Codec + Default + Copy + MaybeSerializeDeserialize + Debug + MaxEncodedLen + TypeInfo;
            type WeightInfo: WeightInfo;
            #[pallet::constant]
            type CollectionLimit: Get<u32> + TypeInfo;
            type StringLimit: Get<u32> + TypeInfo;
    }

    // --- Storage ---

   #[pallet::storage]
    pub type NextTokenId<T: Config<I>, I: 'static = ()> = StorageValue<_, TokenIdOf<T, I>, ValueQuery>;

    #[pallet::storage]
    pub type BlockCounter<T: Config<I>, I: 'static = ()> = StorageValue<_, u32>;

    #[pallet::storage]
    pub type Collections<T: Config<I>, I: 'static = ()> = StorageMap<
        _, 
        Blake2_128Concat, T::ProductTypeId, 
        CollectionOf<T, I>,      
        OptionQuery,
    >;

    #[pallet::storage]
    pub type AvailableItems<T: Config<I>, I: 'static = ()> = StorageDoubleMap<
        _,
        Blake2_128Concat, T::ProductTypeId,
        Blake2_128Concat, TokenIdOf<T, I>, 
        (),
        OptionQuery,
    >;

    #[pallet::storage]
    pub type Products<T: Config<I>, I: 'static = ()> = StorageMap<
        _, 
        Blake2_128Concat, TokenIdOf<T, I>,
        NftOf<T, I>,                 
        OptionQuery,
    >;

    #[pallet::storage]
    pub type CollectionItems<T: Config<I>, I: 'static = ()> = StorageDoubleMap<
        _,
        Blake2_128Concat, T::ProductTypeId,
        Blake2_128Concat, TokenIdOf<T, I>, 
        (),                              
        OptionQuery,
    >;

    #[pallet::storage]
    pub type OwnedProducts<T: Config<I>, I: 'static = ()> = StorageDoubleMap<
        _, 
        Blake2_128Concat, AccountIdFor<T>,  
        Blake2_128Concat, TokenIdOf<T, I>,  
        (),                              
        OptionQuery,
    >;

    #[pallet::storage]
    pub type NftMetadataStorage<T: Config<I>, I: 'static = ()> = StorageMap<
        _, 
        Blake2_128Concat, TokenIdOf<T, I>, 
        MetadataOf<T, I>, 
        OptionQuery
    >;


    #[pallet::event]
    #[pallet::generate_deposit(pub(super) fn deposit_event)]
    pub enum Event<T: Config<I>, I: 'static = ()> {
        NftMinted { token_id: TokenIdOf<T, I>, product_type: T::ProductTypeId },
        NftSold { token_id: TokenIdOf<T, I>, to: AccountIdFor<T>, from: AccountIdFor<T>, price: BalanceFor<T, I>},
        NftBurned { token_id: TokenIdOf<T, I>, owner: AccountIdFor<T>},
        NftFrozenStateChanged { token_id: TokenIdOf<T, I>, is_frozen: bool },
        NftScanned { token_id: TokenIdOf<T, I> },
        NftRedeemed { token_id: TokenIdOf<T, I> },
        CollectionCreated { product_type: T::ProductTypeId, creator: AccountIdFor<T> },
    }

    #[pallet::error]
    pub enum Error<T, I = ()> {
        Unauthorized,
        InvalidTimestamp,
        NoneValue,
        TokenAlreadyExists,
        TokenNotFound,
        TokenFrozen,
        CollectionAlreadyExists,
        CollectionNotFound,
        CollectionDoesntExist,
        NotCollectionOwner,
        CollectionFrozen,
        NotForSale,
        AlreadyOwner,
        AlreadyRedeemed,
        AlreadyScanned,
        CollectionFull
    }

    #[pallet::hooks]
    impl<T: Config<I>, I: 'static> Hooks<BlockNumberFor<T>> for Pallet<T, I> {
        fn on_initialize(_n: BlockNumberFor<T>) -> Weight {
            let db_weights = <T as frame_system::Config>::DbWeight::get();

            let mut total_weight = <<T as Config<I>>::WeightInfo as WeightInfo>::create_collection();

            BlockCounter::<T, I>::mutate(|count| {
                let new_count = count.unwrap_or(0).saturating_add(1);
                *count = Some(new_count);
            });
            
            total_weight = total_weight.saturating_add(db_weights.reads_writes(1, 1));

            total_weight
        }
    }
    #[pallet::call]
    impl<T: Config<I>, I: 'static> Pallet<T, I> {

        #[pallet::call_index(0)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::create_collection())]
        pub fn create_collection(
            origin: OriginFor<T>,
            product_type: T::ProductTypeId,
        ) -> DispatchResult {
            let creator = ensure_signed(origin)?;

            ensure!(!Collections::<T, I>::contains_key(&product_type), Error::<T, I>::CollectionAlreadyExists);

            let collection_details = CollectionOf::<T, I> {
                owner: creator.clone(),
                deposit: BalanceFor::<T, I>::zero(),
                items_count: BoundedVec::default(),
                is_frozen: false,
            };

            Collections::<T, I>::insert(&product_type, collection_details);

            Self::deposit_event(Event::CollectionCreated { product_type, creator });
            Ok(())
        }

        #[pallet::call_index(1)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::mint())]
        pub fn mint(
            origin: OriginFor<T>,
            product_type: T::ProductTypeId,
            price: BalanceFor<T, I>,
        ) -> DispatchResult {
            let issuer = ensure_signed(origin)?;
            let mut collection = Collections::<T, I>::get(&product_type)
                .ok_or(Error::<T, I>::CollectionNotFound)?;
            ensure!(collection.owner == issuer, Error::<T, I>::NotCollectionOwner);
            ensure!(!collection.is_frozen, Error::<T, I>::CollectionFrozen);

            let token_id = NextTokenId::<T, I>::get();
            ensure!(!Products::<T, I>::contains_key(&token_id), Error::<T, I>::TokenAlreadyExists);

            let new_nft = NftOf::<T, I> {
                issuer: issuer.clone(),
                owner: issuer.clone(), 
                product_type: product_type.clone(),
                original_price: price,
                price: price, 
                freeze_account: issuer.clone(),
                status: NFTStatus::Available,
            };


            Products::<T, I>::insert(&token_id, &new_nft);
            OwnedProducts::<T, I>::insert(&issuer, &token_id, ());
            CollectionItems::<T, I>::insert(&product_type, &token_id, ());

            collection.items_count.try_push(token_id.clone()).map_err(|_| Error::<T, I>::CollectionFull)?;
            collection.deposit.saturating_add(new_nft.original_price);
            
            Collections::<T, I>::insert(&product_type, collection);

            NextTokenId::<T, I>::put(token_id.saturating_add(One::one()));
            AvailableItems::<T, I>::insert(&product_type, &token_id, ());

            Self::deposit_event(Event::NftMinted { token_id, product_type });
            Ok(())
        }

        #[pallet::call_index(2)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::buy())]
        pub fn buy(
            origin: OriginFor<T>, 
            token_id: TokenIdOf<T, I>
        ) -> DispatchResult {

        let buyer = ensure_signed(origin)?;
        
        Products::<T, I>::try_mutate(token_id, |maybe_nft| -> DispatchResult {
            let nft = maybe_nft.as_mut().ok_or(Error::<T, I>::TokenNotFound)?;
            let collection = Collections::<T, I>::get(&nft.product_type)
                .ok_or(Error::<T, I>::CollectionNotFound)?;
            ensure!(!collection.is_frozen, Error::<T, I>::CollectionFrozen);
            ensure!(nft.status == NFTStatus::Available, Error::<T, I>::NotForSale);
            ensure!(nft.owner != buyer, Error::<T, I>::AlreadyOwner);

            let seller = nft.owner.clone();
            let price = nft.price; 

            <CurrencyFor<T, I> as Currency<AccountIdFor<T>>>::transfer(
                &buyer, &seller, price, ExistenceRequirement::AllowDeath
            )?;


            OwnedProducts::<T, I>::remove(&seller, &token_id);
            OwnedProducts::<T, I>::insert(&buyer, &token_id, ());

            AvailableItems::<T, I>::remove(&nft.product_type, &token_id);
            
            nft.owner = buyer.clone();
            nft.status = NFTStatus::Sold;

            Ok(())
        })
    }

    #[pallet::call_index(3)]
    #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::sell())]
    pub fn sell(
        origin: OriginFor<T>,
        token_id: TokenIdOf<T, I>,
        price: BalanceFor<T, I>
    ) -> DispatchResult {
        let owner = ensure_signed(origin)?;
        Products::<T, I>::try_mutate(token_id, |maybe_nft| -> DispatchResult {
            let nft = maybe_nft.as_mut().ok_or(Error::<T, I>::TokenNotFound)?;
            let collection = Collections::<T, I>::get(&nft.product_type)
                .ok_or(Error::<T, I>::CollectionNotFound)?;
            ensure!(!collection.is_frozen, Error::<T, I>::CollectionFrozen);
            ensure!(nft.status == NFTStatus::Sold, Error::<T, I>::Unauthorized);
            ensure!(nft.owner == owner, Error::<T, I>::Unauthorized);
            
            
            nft.status = NFTStatus::Available;
            nft.price = price;

            AvailableItems::<T, I>::insert(&nft.product_type, &token_id, ());

            Ok(())
        })
    }

        #[pallet::call_index(4)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::burn())]
        pub fn burn(
            origin: OriginFor<T>,
            token_id: TokenIdOf<T, I>,
        ) -> DispatchResult {
            let owner = ensure_signed(origin)?;

            let nft = Products::<T, I>::get(&token_id).ok_or(Error::<T, I>::TokenNotFound)?;
            
            ensure!(nft.owner == owner, Error::<T, I>::Unauthorized);
            ensure!(nft.status != NFTStatus::Frozen, Error::<T, I>::TokenFrozen);
            
            let collection_id = nft.product_type;
            let collection = Collections::<T, I>::get(&collection_id).ok_or(Error::<T, I>::CollectionNotFound)?;
            ensure!(!collection.is_frozen, Error::<T, I>::CollectionFrozen);

            Collections::<T, I>::try_mutate(collection_id, |maybe_collection| -> DispatchResult {
                let coll = maybe_collection.as_mut().ok_or(Error::<T, I>::CollectionNotFound)?;
                
                let initial_len = coll.items_count.len();
                coll.items_count.retain(|id| id != &token_id);
                
                ensure!(coll.items_count.len() < initial_len, Error::<T, I>::TokenNotFound);
                
                Ok(())
            })?;

            Products::<T, I>::remove(&token_id);
            OwnedProducts::<T, I>::remove(&owner, &token_id);
            CollectionItems::<T, I>::remove(&collection_id, &token_id);
            AvailableItems::<T, I>::remove(&collection_id, &token_id);

            Self::deposit_event(Event::NftBurned { token_id, owner });
            Ok(())
        }
        #[pallet::call_index(5)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::create_collection())]
        pub fn scan(
            origin: OriginFor<T>,
            token_id: TokenIdOf<T, I>,
        ) -> DispatchResult {
            let caller = ensure_signed(origin)?;

            Products::<T, I>::try_mutate(token_id, |maybe_nft| -> DispatchResult {
                let nft = maybe_nft.as_mut().ok_or(Error::<T, I>::TokenNotFound)?;
                ensure!(nft.issuer == caller || nft.freeze_account == caller, Error::<T, I>::Unauthorized);
                
                ensure!(nft.status != NFTStatus::Frozen, Error::<T, I>::TokenFrozen);
                ensure!(nft.status != NFTStatus::Redeemed, Error::<T, I>::AlreadyRedeemed);

                // 3. Logic: Transition to Scanned
                nft.status = NFTStatus::Scanned;

                Self::deposit_event(Event::NftScanned { token_id });
                Ok(())
            })
        }

        #[pallet::call_index(6)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::create_collection())]
        pub fn redeem(
            origin: OriginFor<T>,
            token_id: TokenIdOf<T, I>,
        ) -> DispatchResult {
            let caller = ensure_signed(origin)?;

            Products::<T, I>::try_mutate(token_id, |maybe_nft| -> DispatchResult {
                let nft = maybe_nft.as_mut().ok_or(Error::<T, I>::TokenNotFound)?;


                ensure!(nft.owner == caller || nft.issuer == caller, Error::<T, I>::Unauthorized);
                ensure!(nft.status != NFTStatus::Frozen, Error::<T, I>::TokenFrozen);

                nft.status = NFTStatus::Redeemed;

 
                AvailableItems::<T, I>::remove(&nft.product_type, &token_id);

                Self::deposit_event(Event::NftRedeemed { token_id });
                Ok(())
            })
        }
        #[pallet::call_index(7)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::create_collection())]
        pub fn freeze(
            origin: OriginFor<T>,
            token_id: TokenIdOf<T, I>,
        ) -> DispatchResult {
            let caller = ensure_signed(origin)?;
            Products::<T, I>::try_mutate(token_id, |maybe_nft| -> DispatchResult {
                let nft = maybe_nft.as_mut().ok_or(Error::<T, I>::TokenNotFound)?;
                ensure!(nft.freeze_account == caller, Error::<T, I>::Unauthorized);
                nft.status = NFTStatus::Frozen;
                Self::deposit_event(Event::NftFrozenStateChanged { 
                    token_id, 
                    is_frozen: true 
                });
                Ok(())
            })
        }
        #[pallet::call_index(8)]
        #[pallet::weight(<<T as Config<I>>::WeightInfo as WeightInfo>::create_collection())]
        pub fn freeze_collection(
            origin: OriginFor<T>,
            product_type: T::ProductTypeId,
            freeze: bool,
        ) -> DispatchResult {
            let caller = ensure_signed(origin)?;

            Collections::<T, I>::try_mutate(product_type, |maybe_collection| -> DispatchResult {
                let collection = maybe_collection.as_mut().ok_or(Error::<T, I>::CollectionNotFound)?;

                ensure!(collection.owner == caller, Error::<T, I>::Unauthorized);

                collection.is_frozen = freeze;

                Ok(())
            })
        }
        #[pallet::call_index(9)]
        #[pallet::weight(T::DbWeight::get().reads_writes(1, 1))]
        pub fn set_metadata(
            origin: OriginFor<T>,
            token_id: TokenIdOf<T, I>,
            metadata: MetadataOf<T, I>,
        ) -> DispatchResult {
            let sender = ensure_signed(origin)?;

            let nft = Products::<T, I>::get(&token_id).ok_or(Error::<T, I>::TokenNotFound)?;

            ensure!(nft.owner == sender || nft.issuer == sender, Error::<T, I>::Unauthorized);
            ensure!(nft.status != NFTStatus::Frozen, Error::<T, I>::TokenFrozen);

            NftMetadataStorage::<T, I>::insert(&token_id, metadata);

            Ok(())
        }
    }
}