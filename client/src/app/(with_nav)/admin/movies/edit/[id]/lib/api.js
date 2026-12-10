import { api } from "@/lib/axios";

export async function getMovie(id) {

    
    let response = await api.get(`movies/${id}`)
    
    return response.data
}