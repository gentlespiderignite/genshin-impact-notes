-- genshin-impact-notes module set (build utth-5dadfb)
local weights = {
  core = 4,,
  utils = 9,,
  misc = 6,}

local M = {}

M.BUILD = "utth-5dadfb"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 3 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- thh9-3928
