<?xml version="1.0" encoding="UTF-8"?>
<tileset version="1.10" tiledversion="1.12.2" name="terrain-brush" tilewidth="32" tileheight="32" tilecount="10" columns="5">
 <image source="terrain-brush-32.png" width="160" height="64"/>
  <tile id="0">
   <properties><property name="terrain_id" type="string" value="grass"/></properties>
  </tile>
  <tile id="1">
   <properties><property name="terrain_id" type="string" value="mossy_grass"/></properties>
  </tile>
  <tile id="2">
   <properties><property name="terrain_id" type="string" value="dark_grass"/></properties>
  </tile>
  <tile id="3">
   <properties><property name="terrain_id" type="string" value="mud"/></properties>
  </tile>
  <tile id="4">
   <properties><property name="terrain_id" type="string" value="water"/></properties>
  </tile>
  <tile id="5">
   <properties><property name="terrain_id" type="string" value="dirt"/></properties>
  </tile>
  <tile id="6">
   <properties><property name="terrain_id" type="string" value="bog"/></properties>
  </tile>
  <tile id="7">
   <properties><property name="terrain_id" type="string" value="leaf_litter"/></properties>
  </tile>
  <tile id="8">
   <properties><property name="terrain_id" type="string" value="lichen"/></properties>
  </tile>
  <tile id="9">
   <properties><property name="terrain_id" type="string" value="mixed_ground"/></properties>
  </tile>
 <wangsets>
  <wangset name="Terrain" type="corner" tile="-1">
   <wangcolor name="Grass" color="#79bd5f" tile="-1" probability="1"/>
   <wangcolor name="Mossy Grass" color="#73955b" tile="-1" probability="1"/>
   <wangcolor name="Dark Grass" color="#4b633e" tile="-1" probability="1"/>
   <wangcolor name="Mud" color="#8b664a" tile="-1" probability="1"/>
   <wangcolor name="Water" color="#5b9fd2" tile="-1" probability="1"/>
   <wangcolor name="Dirt" color="#a27b50" tile="-1" probability="1"/>
   <wangcolor name="Bog" color="#78894d" tile="-1" probability="1"/>
   <wangcolor name="Leaf Litter" color="#a4623e" tile="-1" probability="1"/>
   <wangcolor name="Lichen" color="#5f9a78" tile="-1" probability="1"/>
   <wangcolor name="Mixed Ground" color="#899452" tile="-1" probability="1"/>
    <wangtile tileid="0" wangid="0,1,0,1,0,1,0,1"/>
    <wangtile tileid="1" wangid="0,2,0,2,0,2,0,2"/>
    <wangtile tileid="2" wangid="0,3,0,3,0,3,0,3"/>
    <wangtile tileid="3" wangid="0,4,0,4,0,4,0,4"/>
    <wangtile tileid="4" wangid="0,5,0,5,0,5,0,5"/>
    <wangtile tileid="5" wangid="0,6,0,6,0,6,0,6"/>
    <wangtile tileid="6" wangid="0,7,0,7,0,7,0,7"/>
    <wangtile tileid="7" wangid="0,8,0,8,0,8,0,8"/>
    <wangtile tileid="8" wangid="0,9,0,9,0,9,0,9"/>
    <wangtile tileid="9" wangid="0,10,0,10,0,10,0,10"/>
  </wangset>
 </wangsets>
</tileset>
