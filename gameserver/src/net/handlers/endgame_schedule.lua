-- The Client decides from its own tables whether an endgame mode has a current
-- round. When a mode has none, its tab disappears, so the newest finished round
-- gets a later end time. The original time is restored once a round is current.
do local function extend()
    local data = _G.__ENDGAME_SCHEDULE
    local modules = CS.RPG.Client.GlobalVars.s_ModuleManager
    local module = modules and modules.ChallengeModule
    if not data or not module then return end
    local state = _G.__ENDGAME_SCHEDULE_STATE
    if not state or state.module ~= module then
        state = { module = module, modes = {} }
        _G.__ENDGAME_SCHEDULE_STATE = state
    end
    for name, groups in pairs(data.modes) do
        local mode = state.modes[name]
        if not mode then
            mode = { rounds = {} }
            for _, id in ipairs(groups) do
                local group = module:GetChallengeGroupData(id)
                local schedule = group and group.ScheduleData
                if schedule then
                    mode.rounds[#mode.rounds + 1] = {
                        id = id,
                        schedule = schedule,
                        first = schedule.BeginTimeStamp,
                        last = schedule.EndTimeStamp,
                    }
                end
            end
            if #mode.rounds > 0 then state.modes[name] = mode end
        end
        local newest
        for _, round in ipairs(mode.rounds) do
            if data.now >= round.first then
                if data.now < round.last then newest = nil; break end
                if not newest or round.last >= newest.last then newest = round end
            end
        end
        if mode.extended and mode.extended ~= newest then
            mode.extended.schedule.EndTimeStamp = mode.extended.last
            mode.extended = nil
        end
        if newest and newest.schedule.EndTimeStamp ~= data.until_time then
            newest.schedule.EndTimeStamp = data.until_time
            mode.extended = newest
            CS.UnityEngine.Debug.Log('[ENDGAME_SCHEDULE] extended ' .. name .. ' group=' .. newest.id)
        end
    end
end
local ok, err = pcall(extend)
if not ok and _G.__ENDGAME_SCHEDULE_ERROR ~= tostring(err) then
    _G.__ENDGAME_SCHEDULE_ERROR = tostring(err)
    CS.UnityEngine.Debug.Log('[ENDGAME_SCHEDULE] ERROR ' .. tostring(err))
end end
