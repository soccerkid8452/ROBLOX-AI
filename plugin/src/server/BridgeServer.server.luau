-- TITAN Studio Bridge (server): localhost HTTP via HttpService. Token required.
-- Only structured operations are accepted. No arbitrary Luau from network.
local HttpService = game:GetService("HttpService")
local ChangeHistoryService = game:GetService("ChangeHistoryService")

local Bridge = {}
Bridge.Port = 0
Bridge.Token = ""

function Bridge.setEndpoint(port: number, token: string)
	Bridge.Port = port
	Bridge.Token = token
end

local ALLOWED = {
	CreateInstance = true, SetProperty = true, CreateFolder = true, CreateScript = true,
	UpdateScript = true, CreateScreenGui = true, CreateUIElement = true, CreateModel = true,
	CreateTerrain = true, ConfigureLighting = true, CreateParticleEffect = true,
	CreateAttachment = true, InspectObject = true, ReadScript = true, ReportError = true,
}

local function resolveTarget(path: string): Instance?
	local cur: Instance = game
	for part in string.gmatch(path, "[^/]+") do
		local nxt = cur:FindFirstChild(part)
		if not nxt then return nil end
		cur = nxt
	end
	return cur
end

local function applyOp(op: any): (boolean, string)
	local kind = op.kind
	if not ALLOWED[kind] then return false, "Not allowlisted: " .. tostring(kind) end
	if kind == "InspectObject" then return true, "inspect queued" end
	if kind == "ReportError" then warn("[TITAN] " .. tostring(op.name)); return true, "reported" end
	local parent = resolveTarget(op.target or "workspace")
	if not parent then return false, "Target not found: " .. tostring(op.target) end
	if parent:FindFirstChild(op.name) then return false, "Name conflict: " .. tostring(op.name) end
	local ok, err = pcall(function()
		ChangeHistoryService:SetWaypoint("TITAN " .. kind)
		if kind == "CreateFolder" then
			local f = Instance.new("Folder"); f.Name = op.name; f.Parent = parent
		elseif kind == "CreateInstance" or kind == "CreateModel" then
			local inst = Instance.new(op.class_name or "Part"); inst.Name = op.name
			local p = op.properties or {}
			if p.Size then inst.Size = Vector3.new(p.Size[1], p.Size[2], p.Size[3]) end
			if p.Position then inst.Position = Vector3.new(p.Position[1], p.Position[2], p.Position[3]) end
			if p.Anchored ~= nil then inst.Anchored = p.Anchored end
			if p.Color then inst.Color = Color3.fromRGB(p.Color[1]*255, p.Color[2]*255, p.Color[3]*255) end
			inst.Parent = parent
		elseif kind == "CreateScript" then
			local s = Instance.new("Script"); s.Name = op.name; s.Source = op.script_source or ""; s.Parent = parent
		elseif kind == "UpdateScript" then
			local s = parent:FindFirstChild(op.name)
			if s and s:IsA("Script") then s.Source = op.script_source or "" end
		elseif kind == "CreateScreenGui" then
			local g = Instance.new("ScreenGui"); g.Name = op.name; g.Parent = parent
		elseif kind == "CreateUIElement" then
			local e = Instance.new("Frame"); e.Name = op.name; e.Parent = parent
		elseif kind == "CreateParticleEffect" then
			local a = Instance.new("Attachment"); a.Name = op.name; a.Parent = parent
			local pe = Instance.new("ParticleEmitter"); pe.Parent = a
		elseif kind == "CreateAttachment" then
			local a = Instance.new("Attachment"); a.Name = op.name; a.Parent = parent
		elseif kind == "SetProperty" then
			local t = parent:FindFirstChild(op.name)
			if t then
				for k, v in pairs(op.properties or {}) do
					pcall(function() t[k] = v end)
				end
			end
		elseif kind == "ConfigureLighting" then
			local l = game:GetService("Lighting")
			for k, v in pairs(op.properties or {}) do pcall(function() l[k] = v end) end
		elseif kind == "CreateTerrain" then
			local region = Region3.new(Vector3.new(-32, 0, -32), Vector3.new(32, 8, 32))
			workspace.Terrain:FillBall(Vector3.new(0, 0, 0), 16, Enum.Material.Grass)
		end
	end)
	if not ok then return false, tostring(err) end
	return true, "applied"
end

function Bridge.pullOps(): any
	if Bridge.Port == 0 then return nil end
	local ok, res = pcall(function()
		return HttpService:RequestAsync({
			Url = string.format("http://127.0.0.1:%d/bridge", Bridge.Port),
			Method = "POST",
			Headers = { ["Content-Type"] = "application/json" },
			Body = HttpService:JSONEncode({ token = Bridge.Token, kind = "pull_ops", payload = {} }),
		})
	end)
	if not ok then return nil end
	local decoded = HttpService:JSONDecode(res)
	if decoded.message == "" then return {} end
	local ops = HttpService:JSONDecode(decoded.message)
	return ops
end

function Bridge.applyAll(ops: any): (number, number)
	local applied, failed = 0, 0
	for _, op in ipairs(ops or {}) do
		local ok, _ = applyOp(op)
		if ok then applied += 1 else failed += 1 end
	end
	return applied, failed
end

function Bridge.inspect(): any
	local nodes = {}
	for _, svc in ipairs(game:GetChildren()) do
		table.insert(nodes, { name = svc.Name, class = svc.ClassName, children = #svc:GetChildren() })
	end
	return { project = game.Name, nodes = nodes, ts = os.time() }
end

return Bridge
