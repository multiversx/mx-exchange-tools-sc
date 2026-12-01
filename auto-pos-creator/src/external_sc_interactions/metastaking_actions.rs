multiversx_sc::imports!();

use common_structs::PaymentsVec;
use farm_staking_proxy::proxy_actions::stake::ProxyTrait as _;
use farm_staking_proxy::result_types::StakeProxyResult;

#[multiversx_sc::module]
pub trait MetastakingActionsModule {
    fn call_metastaking_stake(
        &self,
        sc_address: ManagedAddress,
        user: ManagedAddress,
        payments: PaymentsVec<Self::Api>,
    ) -> StakeProxyResult<Self::Api> {
        self.metastaking_proxy(sc_address)
            .stake_farm_tokens(OptionalValue::Some(user))
            .with_multi_token_transfer(payments)
            .returns(ReturnsResult)
            .sync_call()
    }

    #[proxy]
    fn metastaking_proxy(&self, sc_address: ManagedAddress)
        -> farm_staking_proxy::Proxy<Self::Api>;
}
