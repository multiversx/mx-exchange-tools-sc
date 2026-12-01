multiversx_sc::imports!();

#[multiversx_sc::module]
pub trait WhitelistsModule: utils::UtilsModule {
    #[only_owner]
    #[endpoint(addFarmsToWhitelist)]
    fn add_farms_to_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        self.add_to_whitelist(&mut self.farm_whitelist(), addresses);
    }

    #[only_owner]
    #[endpoint(removeFarmsFromWhitelist)]
    fn remove_farms_from_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        self.remove_from_whitelist(&mut self.farm_whitelist(), addresses);
    }

    #[only_owner]
    #[endpoint(addMetastakingToWhitelist)]
    fn add_metastaking_to_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        self.add_to_whitelist(&mut self.metastaking_whitelist(), addresses);
    }

    #[only_owner]
    #[endpoint(removeMetastakingFromWhitelist)]
    fn remove_metastaking_from_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        self.remove_from_whitelist(&mut self.metastaking_whitelist(), addresses);
    }

    #[only_owner]
    #[endpoint(addFarmStakingToWhitelist)]
    fn add_farm_staking_to_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        self.add_to_whitelist(&mut self.farm_staking_whitelist(), addresses);
    }

    #[only_owner]
    #[endpoint(removeFarmStakingFromWhitelist)]
    fn remove_farm_staking_from_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        self.remove_from_whitelist(&mut self.farm_staking_whitelist(), addresses);
    }

    fn add_to_whitelist(
        &self,
        mapper: &mut UnorderedSetMapper<ManagedAddress>,
        addresses: MultiValueEncoded<ManagedAddress>,
    ) {
        for address in addresses {
            self.require_sc_address(&address);
            require!(mapper.insert(address), "Address already whitelisted");
        }
    }

    fn remove_from_whitelist(
        &self,
        mapper: &mut UnorderedSetMapper<ManagedAddress>,
        addresses: MultiValueEncoded<ManagedAddress>,
    ) {
        for address in addresses {
            require!(mapper.swap_remove(&address), "Address not whitelisted");
        }
    }

    fn require_whitelisted_farm(&self, address: &ManagedAddress) {
        require!(
            self.farm_whitelist().contains(address),
            "Farm not whitelisted"
        );
    }

    fn require_whitelisted_metastaking(&self, address: &ManagedAddress) {
        require!(
            self.metastaking_whitelist().contains(address),
            "Metastaking not whitelisted"
        );
    }

    fn require_whitelisted_farm_staking(&self, address: &ManagedAddress) {
        require!(
            self.farm_staking_whitelist().contains(address),
            "Farm staking not whitelisted"
        );
    }

    #[view(getFarmWhitelist)]
    #[storage_mapper("farmWhitelist")]
    fn farm_whitelist(&self) -> UnorderedSetMapper<ManagedAddress>;

    #[view(getMetastakingWhitelist)]
    #[storage_mapper("metastakingWhitelist")]
    fn metastaking_whitelist(&self) -> UnorderedSetMapper<ManagedAddress>;

    #[view(getFarmStakingWhitelist)]
    #[storage_mapper("farmStakingWhitelist")]
    fn farm_staking_whitelist(&self) -> UnorderedSetMapper<ManagedAddress>;
}
