package com.appelclient;

import net.minecraft.client.Minecraft;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.fml.client.registry.ClientRegistry;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.event.FMLInitializationEvent;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.InputEvent;
import org.lwjgl.input.Keyboard;

@Mod(modid = AppelClientClassic.MOD_ID, version = AppelClientClassic.VERSION, name = "Appel Client Classic")
public final class AppelClientClassic {
    public static final String MOD_ID = "appelclient";
    public static final String VERSION = "1.0.0";
    private static final KeyBinding OPEN_MENU = new KeyBinding("key.appelclient.open_menu", Keyboard.KEY_RSHIFT, "key.categories.appelclient");

    @Mod.EventHandler
    public void init(FMLInitializationEvent event) {
        ClientRegistry.registerKeyBinding(OPEN_MENU);
        MinecraftForge.EVENT_BUS.register(this);
    }

    @SubscribeEvent
    public void onKeyInput(InputEvent.KeyInputEvent event) {
        if (OPEN_MENU.isPressed()) {
            Minecraft.getMinecraft().displayGuiScreen(new AppelMenuScreen());
        }
    }
}
