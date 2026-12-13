var mapFile = tiled.scriptArguments[0]
var registryPath = tiled.scriptArguments[1]
var resultPath = tiled.scriptArguments[2]
var registry = new TextFile(registryPath, TextFile.ReadOnly)
var terrainIds = registry.readAll().trim().split(/\r?\n/).slice(1).map(function (line) {
    return line.split("\t")[0]
})
registry.close()

var format = tiled.mapFormatForFile(mapFile)
if (!format)
    throw new Error("No Tiled map format for " + mapFile)
var map = format.read(mapFile)
var tileset = map.tilesets.find(function (item) { return item.name === "terrain-brush" })
if (!tileset)
    throw new Error("terrain-brush not loaded by level map")
var wangSet = tileset.wangSets.find(function (item) { return item.name === "Ground Terrain" })
if (!wangSet || wangSet.colorCount !== terrainIds.length || wangSet.imageTile.id !== 0)
    throw new Error("Ground Terrain does not represent every registered terrain")
var ground = map.layers.find(function (layer) { return layer.name === "Ground" })
if (!ground)
    throw new Error("Ground layer not found")

for (var index = 0; index < terrainIds.length; ++index) {
    if (tileset.tile(index).property("terrain_id") !== terrainIds[index])
        throw new Error("Terrain swatch does not match " + terrainIds[index])
    var edit = ground.wangEdit(wangSet)
    var color = index + 1
    edit.setCorner(1, 1, color)
    edit.setCorner(2, 1, color)
    edit.setCorner(1, 2, color)
    edit.setCorner(2, 2, color)
    var tile = edit.generate().tileAt(1, 1)
    if (!tile || tile.property("terrain_id") !== terrainIds[index])
        throw new Error("Terrain Brush could not paint " + terrainIds[index])
}

var result = new TextFile(resultPath, TextFile.WriteOnly)
result.write("PASS")
result.commit()
tiled.log("Terrain Brush painted all " + terrainIds.length + " registered terrains on generated layers")
