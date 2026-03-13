import React from 'react';
import {createBottomTabNavigator} from '@react-navigation/bottom-tabs';
import {Text, View} from 'react-native';

const Tab = createBottomTabNavigator();

const Screen = ({label}: {label: string}) => (
  <View style={{flex: 1, justifyContent: 'center', alignItems: 'center'}}>
    <Text>{label}</Text>
  </View>
);

export default function MainTabs() {
  return (
    <Tab.Navigator>
      <Tab.Screen name="Chats">{() => <Screen label="Chats" />}</Tab.Screen>
      <Tab.Screen name="Status">{() => <Screen label="Status" />}</Tab.Screen>
      <Tab.Screen name="Calls">{() => <Screen label="Calls" />}</Tab.Screen>
      <Tab.Screen name="Channels">{() => <Screen label="Channels" />}</Tab.Screen>
      <Tab.Screen name="Discover">{() => <Screen label="Discover" />}</Tab.Screen>
      <Tab.Screen name="Settings">{() => <Screen label="Settings" />}</Tab.Screen>
    </Tab.Navigator>
  );
}
