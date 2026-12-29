-- ListStudio-only tool: offline scene diagnostics for mobile creators.
-- Reports common performance risks and offers safe, explicit fixes.

local Workspace = game:GetService("Workspace")
local Selection = game:GetService("Selection")
local ChangeHistoryService = game:GetService("ChangeHistoryService")

local toolbar = plugin:CreateToolbar("ListStudio")
local button = toolbar:CreateButton("SceneDoctor", "Открыть проверку сцены ListStudio", "")
button.ClickableWhenViewportHidden = true

local widgetInfo = DockWidgetPluginGuiInfo.new(
    Enum.InitialDockState.Right, false, false, 310, 390, 260, 260
)
local widget = plugin:CreateDockWidgetPluginGui("ListStudioSceneDoctor", widgetInfo)
widget.Title = "ListStudio • Проверка сцены"

local root = Instance.new("Frame")
root.Name = "Root"
root.Size = UDim2.fromScale(1, 1)
root.BackgroundColor3 = Color3.fromRGB(24, 29, 26)
root.BorderSizePixel = 0
root.Parent = widget

local title = Instance.new("TextLabel")
title.Size = UDim2.new(1, -24, 0, 38)
title.Position = UDim2.fromOffset(12, 8)
title.BackgroundTransparency = 1
title.Text = "Проверка производительности"
title.TextColor3 = Color3.fromRGB(110, 245, 135)
title.TextSize = 17
title.Font = Enum.Font.GothamBold
title.TextXAlignment = Enum.TextXAlignment.Left
title.Parent = root

local report = Instance.new("TextLabel")
report.Size = UDim2.new(1, -24, 1, -150)
report.Position = UDim2.fromOffset(12, 50)
report.BackgroundColor3 = Color3.fromRGB(32, 39, 35)
report.BorderSizePixel = 0
report.TextColor3 = Color3.fromRGB(232, 239, 234)
report.TextSize = 13
report.Font = Enum.Font.Gotham
report.TextWrapped = true
report.TextYAlignment = Enum.TextYAlignment.Top
report.TextXAlignment = Enum.TextXAlignment.Left
report.Text = "Нажми «Проверить сцену», чтобы найти возможные проблемы."
report.Parent = root

local function makeButton(text, y, color)
    local b = Instance.new("TextButton")
    b.Size = UDim2.new(1, -24, 0, 32)
    b.Position = UDim2.new(0, 12, 1, y)
    b.BackgroundColor3 = color
    b.BorderSizePixel = 0
    b.Text = text
    b.TextColor3 = Color3.fromRGB(255, 255, 255)
    b.TextSize = 13
    b.Font = Enum.Font.GothamSemibold
    b.Parent = root
    return b
end

local scanButton = makeButton("Проверить сцену", -112, Color3.fromRGB(42, 155, 78))
local selectButton = makeButton("Выделить незакреплённые", -74, Color3.fromRGB(48, 91, 65))
local anchorButton = makeButton("Закрепить выделенные детали", -36, Color3.fromRGB(48, 91, 65))

local unanchoredParts = {}
local lastScan = "Сцена ещё не проверена."

local function scan()
    local parts, unanchored, transparent, lights, scripts = 0, 0, 0, 0, 0
    local candidates = {}
    for _, item in ipairs(Workspace:GetDescendants()) do
        if item:IsA("BasePart") then
            parts += 1
            if not item.Anchored then
                unanchored += 1
                table.insert(candidates, item)
            end
            if item.Transparency >= 0.95 then
                transparent += 1
            end
        elseif item:IsA("PointLight") or item:IsA("SpotLight") or item:IsA("SurfaceLight") then
            lights += 1
        elseif item:IsA("Script") or item:IsA("LocalScript") then
            scripts += 1
        end
    end
    unanchoredParts = candidates
    local warnings = {}
    if unanchored > 0 then
        table.insert(warnings, "• Незакреплённые детали: " .. unanchored)
    end
    if lights > 35 then
        table.insert(warnings, "• Много источников света: " .. lights)
    end
    if transparent > 80 then
        table.insert(warnings, "• Почти невидимые детали: " .. transparent)
    end
    if #warnings == 0 then
        table.insert(warnings, "• Явных проблем по базовым проверкам нет.")
    end
    lastScan = "РЕЗУЛЬТАТ СКАНИРОВАНИЯ\n\nДеталей: " .. parts
        .. "\nНезакреплённых: " .. unanchored
        .. "\nПочти невидимых: " .. transparent
        .. "\nИсточников света: " .. lights
        .. "\nСкриптов: " .. scripts
        .. "\n\nРЕКОМЕНДАЦИИ\n" .. table.concat(warnings, "\n")
        .. "\n\nЭто быстрые эвристики, а не полный профайлер."
    report.Text = lastScan
end

scanButton.Activated:Connect(scan)

selectButton.Activated:Connect(function()
    if #unanchoredParts == 0 then
        scan()
    end
    Selection:Set(unanchoredParts)
end)

anchorButton.Activated:Connect(function()
    local selected = Selection:Get()
    local changed = 0
    ChangeHistoryService:SetWaypoint("ListStudio: до закрепления деталей")
    for _, item in ipairs(selected) do
        if item:IsA("BasePart") and not item.Anchored then
            item.Anchored = true
            changed += 1
        end
    end
    ChangeHistoryService:SetWaypoint("ListStudio: закрепить выбранные детали")
    scan()
    report.Text = "Готово: закреплено деталей — " .. changed
        .. ". Действие можно отменить через Undo.\n\n" .. report.Text
end)

button.Click:Connect(function()
    widget.Enabled = not widget.Enabled
    button:SetActive(widget.Enabled)
    if widget.Enabled then
        scan()
    end
end)

plugin.Unloading:Connect(function()
    widget:Destroy()
end)
