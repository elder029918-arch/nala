import { persisted } from '../../lib/persisted';
import { initialWater, migrateWater } from './model';

export const water = persisted('water', initialWater(), migrateWater);
