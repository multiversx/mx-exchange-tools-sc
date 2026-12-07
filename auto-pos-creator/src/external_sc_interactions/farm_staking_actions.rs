multiversx_sc::imports!();

use common_structs::PaymentsVec;
use farm::EnterFarmResultType;
use farm_staking::stake_farm::ProxyTrait as OtherProxyTrait;

#[multiversx_sc::module]
pub trait FarmStakingActionsModule {
    fn call_farm_staking_stake(
        &self,
        sc_address: ManagedAddress,
        user: ManagedAddress,
        tokens: PaymentsVec<Self::Api>,
    ) -> EnterFarmResultType<Self::Api> {
        self.farm_staking_proxy(sc_address)
            .stake_farm_endpoint(OptionalValue::Some(user))
            .with_multi_token_transfer(tokens)
            .returns(ReturnsResult)
            .sync_call()
    }

    #[proxy]
    fn farm_staking_proxy(&self, sc_address: ManagedAddress) -> farm_staking::Proxy<Self::Api>;
}
