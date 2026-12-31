package com.appelclient.client;

import net.minecraft.client.gui.GuiGraphics;
import net.minecraft.client.gui.components.Button;
import net.minecraft.client.gui.screens.Screen;
import net.minecraft.network.chat.Component;

public final class AppelMenuScreen extends Screen {
    public AppelMenuScreen() {
        super(Component.literal("Appel Client"));
    }

    @Override
    protected void init() {
        int panelWidth = 520;
        int left = (this.width - panelWidth) / 2;
        int top = (this.height - 300) / 2;

        this.addRenderableWidget(Button.builder(Component.literal("Close"), button -> this.onClose())
                .bounds(left + panelWidth - 92, top + 250, 76, 26)
                .build());
        this.addRenderableWidget(Button.builder(Component.literal("HUD modules"), button -> {})
                .bounds(left + 24, top + 78, 145, 32)
                .build());
        this.addRenderableWidget(Button.builder(Component.literal("Cosmetics"), button -> {})
                .bounds(left + 185, top + 78, 145, 32)
                .build());
        this.addRenderableWidget(Button.builder(Component.literal("Settings"), button -> {})
                .bounds(left + 346, top + 78, 145, 32)
                .build());
    }

    @Override
    public void render(GuiGraphics graphics, int mouseX, int mouseY, float delta) {
        this.renderTransparentBackground(graphics);
        int panelWidth = 520;
        int panelHeight = 300;
        int left = (this.width - panelWidth) / 2;
        int top = (this.height - panelHeight) / 2;
        graphics.fill(left, top, left + panelWidth, top + panelHeight, 0xF20F1018);
        graphics.fill(left, top, left + panelWidth, top + 3, 0xFF9B70FF);
        graphics.drawString(this.font, "Appel Client", left + 24, top + 24, 0xFFFFFFFF);
        graphics.drawString(this.font, "Client menu", left + 24, top + 43, 0xFFA9A5B8);
        graphics.drawString(this.font, "Visual and quality-of-life features", left + 24, top + 142, 0xFF8E8A9C);
        graphics.drawString(this.font, "Press Right Shift to close", left + 24, top + 250, 0xFF8E8A9C);
        super.render(graphics, mouseX, mouseY, delta);
    }

    @Override
    public boolean isPauseScreen() {
        return false;
    }
}
