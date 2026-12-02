import { api } from "@/lib/axios";

export async function getSeries() {

    
    let response = await api.get(`series`)
    
    return response.data
}
