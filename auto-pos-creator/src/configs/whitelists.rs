multiversx_sc::imports!();

#[multiversx_sc::module]
pub trait WhitelistsModule: utils::UtilsModule {
    #[only_owner]
    #[endpoint(addToWhitelist)]
    fn add_to_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        let mut whitelist = self.whitelist();
        for address in addresses {
            self.require_sc_address(&address);
            require!(whitelist.insert(address), "Address already whitelisted");
        }
    }

    #[only_owner]
    #[endpoint(removeFromWhitelist)]
    fn remove_from_whitelist(&self, addresses: MultiValueEncoded<ManagedAddress>) {
        let mut whitelist = self.whitelist();
        for address in addresses {
            require!(whitelist.swap_remove(&address), "Address not whitelisted");
        }
    }

    fn require_whitelisted(&self, address: &ManagedAddress) {
        require!(
            self.whitelist().contains(address),
            "Address not whitelisted"
        );
    }

    #[view(getWhitelist)]
    #[storage_mapper("whitelist")]
    fn whitelist(&self) -> UnorderedSetMapper<ManagedAddress>;
}
