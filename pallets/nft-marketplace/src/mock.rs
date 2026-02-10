use crate as pallet_nft_marketplace;
use frame_support::{
	derive_impl, parameter_types, sp_runtime::BuildStorage, traits::{ConstU32, ConstU64}
};

#[derive(scale_info::TypeInfo)]
pub struct MockCollectionLimit;
impl frame_support::traits::Get<u32> for MockCollectionLimit {
    fn get() -> u32 { 100 }
}

#[derive(scale_info::TypeInfo)]
pub struct MockStringSizeLimit;
impl frame_support::traits::Get<u32> for MockStringSizeLimit {
    fn get() -> u32 { 100 }
}
type Block = frame_system::mocking::MockBlock<Test>;

#[frame_support::runtime]
mod runtime {
	#[runtime::runtime]
	#[runtime::derive(
		RuntimeCall,
		RuntimeEvent,
		RuntimeError,
		RuntimeOrigin,
		RuntimeFreezeReason,
		RuntimeHoldReason,
		RuntimeSlashReason,
		RuntimeLockId,
		RuntimeTask,
		RuntimeViewFunction
	)]
	pub struct Test;

	#[runtime::pallet_index(0)]
	pub type System = frame_system::Pallet<Test>;

	#[runtime::pallet_index(1)]
	pub type Timestamp = pallet_timestamp::Pallet<Test>;

	#[runtime::pallet_index(2)]
	pub type Balances = pallet_balances::Pallet<Test>;

	#[runtime::pallet_index(3)]
	pub type NftMarketplace = pallet_nft_marketplace::Pallet<Test>;
}

#[derive_impl(frame_system::config_preludes::TestDefaultConfig)]
impl frame_system::Config for Test {
	type Block = Block;
	type AccountData = pallet_balances::AccountData<u64>;
}

#[derive_impl(pallet_balances::config_preludes::TestDefaultConfig)]
impl pallet_balances::Config for Test {
	type AccountStore = System;
	type WeightInfo = pallet_balances::weights::SubstrateWeight<Self>;
	type Balance = u64;
	type ExistentialDeposit = ConstU64<1>;
}

#[derive_impl(pallet_timestamp::config_preludes::TestDefaultConfig)]
impl pallet_timestamp::Config for Test {
	type Moment = u64;
	type MinimumPeriod = ConstU64<1>;
	type WeightInfo = pallet_timestamp::weights::SubstrateWeight<Self>;
}

impl pallet_nft_marketplace::Config for Test {
	type RuntimeEvent = RuntimeEvent;
	type WeightInfo = pallet_nft_marketplace::weights::SubstrateWeight<Self>;
	
	// Mapping your custom types to mock primitives
	type TokenId = u32;
	type ProductTypeId = u32;

	// BoundedVec limit for the mock environment
	type CollectionLimit = MockCollectionLimit;
	type StringLimit = MockStringSizeLimit;
}

/// Build genesis storage for the mock runtime.
pub fn new_test_ext() -> sp_io::TestExternalities {
	let t = frame_system::GenesisConfig::<Test>::default()
		.build_storage()
		.unwrap();

	let mut ext = sp_io::TestExternalities::new(t);
	
	ext.execute_with(|| {
		System::set_block_number(1);
		
		// Setup whitelisted caller for benchmarking
		// Account ID 100 will be our "privileged" user for tests
		let caller = 100u64; 
		let _ = <Balances as frame_support::traits::Currency<u64>>::make_free_balance_be(
			&caller, 
			1_000_000
		);
	});
	
	ext
}