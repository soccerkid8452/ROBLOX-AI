-- TITAN Studio Bridge dock widget (client). Toolbar button + status + Apply/Undo.
local toolbar = plugin:CreateToolbar("TITAN Studio Bridge")
local button = toolbar:CreateButton("TITAN", "Toggle TITAN Bridge", "rbxassetid://0")
button.ClickableWhenViewportHidden = true

local info = DockWidgetPluginGuiInfo.new(Enum.InitialDockState.Float, false, false, 320, 420, 240, 300)
local widget = plugin:CreateDockWidgetPluginGui("TITANBridge", info)
widget.Title = "TITAN Studio Bridge"
widget.Name = "TITANBridge"

local status = Instance.new("TextLabel")
status.Size = UDim2.new(1, -8, 0, 24); status.Position = UDim2.new(0, 4, 0, 4)
status.Text = "Disconnected"; status.Parent = widget

local portBox = Instance.new("TextBox"); portBox.Size = UDim2.new(1, -8, 0, 28); portBox.Position = UDim2.new(0, 4, 0, 32)
portBox.PlaceholderText = "Port (from TITAN app)"; portBox.Parent = widget
local tokenBox = Instance.new("TextBox"); tokenBox.Size = UDim2.new(1, -8, 0, 28); tokenBox.Position = UDim2.new(0, 4, 0, 64)
tokenBox.PlaceholderText = "Session token"; tokenBox.Parent = widget

local applyBtn = Instance.new("TextButton"); applyBtn.Size = UDim2.new(1, -8, 0, 32); applyBtn.Position = UDim2.new(0, 4, 0, 100)
applyBtn.Text = "Pull & Apply"; applyBtn.Parent = widget
local undoBtn = Instance.new("TextButton"); undoBtn.Size = UDim2.new(1, -8, 0, 32); undoBtn.Position = UDim2.new(0, 4, 0, 136)
undoBtn.Text = "Undo (ChangeHistoryService)"; undoBtn.Parent = widget
local inspectBtn = Instance.new("TextButton"); inspectBtn.Size = UDim2.new(1, -8, 0, 32); inspectBtn.Position = UDim2.new(0, 4, 0, 172)
inspectBtn.Text = "Inspect project"; inspectBtn.Parent = widget

local HttpService = game:GetService("HttpService")
local ChangeHistoryService = game:GetService("ChangeHistoryService")
local Server = require(game:GetService("ServerScriptService"):WaitForChild("TITANBridgeServer"))

button.Click:Connect(function() widget.Enabled = not widget.Enabled end)
applyBtn.Click:Connect(function()
	local port = tonumber(portBox.Text) or 0
	local token = tokenBox.Text
	if port == 0 or token == "" then status.Text = "Enter port + token first"; return end
	Server.setEndpoint(port, token)
	local ops = Server.pullOps()
	if not ops then status.Text = "Connection failed"; return end
	local a, f = Server.applyAll(ops)
	status.Text = string.format("Applied %d, failed %d", a, f)
end)
undoBtn.Click:Connect(function()
	ChangeHistoryService:TryUndo()
	status.Text = "Undo requested"
end)
inspectBtn.Click:Connect(function()
	local port = tonumber(portBox.Text) or 0
	local token = tokenBox.Text
	if port == 0 or token == "" then status.Text = "Enter port + token first"; return end
	local data = Server.inspect()
	local ok, res = pcall(function()
		return HttpService:RequestAsync({
			Url = string.format("http://127.0.0.1:%d/bridge", port),
			Method = "POST",
			Headers = { ["Content-Type"] = "application/json" },
			Body = HttpService:JSONEncode({ token = token, kind = "report_inspection", payload = data }),
		})
	end)
	status.Text = ok and "Inspection sent" or "Inspection failed"
end)
