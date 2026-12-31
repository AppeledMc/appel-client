package com.appelclient;

import net.fabricmc.api.ClientModInitializer;

/** Client-only bootstrap. Tab-list identification will use a server handshake
 * so it never guesses that another player is running Appel Client. */
public final class AppelClientClient implements ClientModInitializer {
    @Override
    public void onInitializeClient() {
        AppelClient.LOGGER.info("Appel Client client features loaded.");
    }
}
