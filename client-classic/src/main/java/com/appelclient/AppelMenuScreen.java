package com.appelclient;

import net.minecraft.client.gui.GuiButton;
import net.minecraft.client.gui.GuiScreen;

public final class AppelMenuScreen extends GuiScreen {
    private int left;
    private int top;

    @Override
    public void initGui() {
        int panelWidth = 520;
        left = (width - panelWidth) / 2;
        top = (height - 300) / 2;
        buttonList.add(new GuiButton(0, left + panelWidth - 92, top + 250, 76, 26, "Close"));
        buttonList.add(new GuiButton(1, left + 24, top + 78, 145, 32, "HUD modules"));
        buttonList.add(new GuiButton(2, left + 185, top + 78, 145, 32, "Cosmetics"));
        buttonList.add(new GuiButton(3, left + 346, top + 78, 145, 32, "Settings"));
    }

    @Override
    protected void actionPerformed(GuiButton button) {
        if (button.id == 0) mc.displayGuiScreen(null);
    }

    @Override
    public void drawScreen(int mouseX, int mouseY, float partialTicks) {
        drawDefaultBackground();
        drawRect(left, top, left + 520, top + 300, 0xF20F1018);
        drawRect(left, top, left + 520, top + 3, 0xFF9B70FF);
        drawString(fontRendererObj, "Appel Client", left + 24, top + 24, 0xFFFFFFFF);
        drawString(fontRendererObj, "Client menu", left + 24, top + 43, 0xFFA9A5B8);
        drawString(fontRendererObj, "Visual and quality-of-life features", left + 24, top + 142, 0xFF8E8A9C);
        drawString(fontRendererObj, "Press Right Shift to close", left + 24, top + 250, 0xFF8E8A9C);
        super.drawScreen(mouseX, mouseY, partialTicks);
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }
}
